#!/usr/bin/env python3
"""Tests for regen-shape.py.

    python3 -m unittest discover -s .github/scripts

Stdlib only, no network: classification runs against a throwaway git repo and
the review gate takes the permission lookup as a parameter. The cases that
matter are the ones that must NOT autoland: a dependency added next to a
version stamp, a build script, the vendored runtime, and an approval that is
stale, a bot's, or from someone without write access.
"""

from __future__ import annotations

import contextlib
import importlib.util
import io
import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

_SCRIPT = Path(__file__).resolve().parent / "regen-shape.py"
_spec = importlib.util.spec_from_file_location("regen_shape", _SCRIPT)
rs = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(rs)


MANIFEST = '''\
[package]
name = "hedra-cli"
version = "{version}"
description = "Command-line interface for the Hedra Web API — API spec {spec}"

[dependencies]
anyhow = "1"
reqwest = {{ version = "{reqwest}", default-features = false }}
{extra}
[dependencies.hedra_cli_sdk]
path = "hedra-cli-sdk"
version = "{version}"
'''

LOCK = '''\
version = 4

[[package]]
name = "anyhow"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "{checksum}"

[[package]]
name = "hedra-cli"
version = "{version}"
dependencies = [
 "anyhow",
 "hedra_cli_sdk",
]

[[package]]
name = "hedra_cli_sdk"
version = "{version}"
'''


MEMBER_MANIFEST = '''\
[package]
name = "hedra_cli_sdk"
version = "{version}"

[dependencies]
serde = {{ version = "1", features = ["derive"] }}
'''


def manifest(version="1.0.0", spec="3.0.0", extra="", reqwest="0.12"):
    return MANIFEST.format(version=version, spec=spec, extra=extra, reqwest=reqwest)


def lock(version="1.0.0", checksum="aa"):
    return LOCK.format(version=version, checksum=checksum)


class RepoTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self._cwd = os.getcwd()
        os.chdir(self._tmp.name)
        self.addCleanup(os.chdir, self._cwd)
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.email", "t@example.com")
        self.git("config", "user.name", "t")
        self.git("config", "commit.gpgsign", "false")
        self.write("Cargo.toml", manifest())
        self.write("hedra-cli-sdk/Cargo.toml", MEMBER_MANIFEST.format(version="1.0.0"))
        self.write("Cargo.lock", lock())
        self.write("hedra-cli-types/src/types/a.rs", "pub struct A;\n")
        self.write("src/http.rs", "fn client() {}\n")
        self.base = self.commit()

    def git(self, *args):
        return subprocess.run(
            ["git", *args], check=True, stdout=subprocess.PIPE, text=True
        ).stdout.strip()

    def write(self, path, text):
        Path(path).parent.mkdir(parents=True, exist_ok=True)
        Path(path).write_text(text)

    def commit(self):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "c")
        return self.git("rev-parse", "HEAD")

    def classify(self, path):
        return rs.classify(path, self.base, "HEAD")

    def run_main(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            rc = rs.main(["regen-shape.py", self.base, "HEAD"])
        return rc, out.getvalue()


class ClassifyTest(RepoTest):
    def test_generated_sources_autoland(self):
        self.write("hedra-cli-types/src/types/a.rs", "pub struct A(u8);\n")
        self.write("hedra-cli-sdk/src/api/new.rs", "pub fn f() {}\n")
        self.commit()
        self.assertEqual(self.classify("hedra-cli-types/src/types/a.rs"), "autoland")
        self.assertEqual(self.classify("hedra-cli-sdk/src/api/new.rs"), "autoland")

    def test_version_and_spec_stamps_autoland(self):
        self.write("Cargo.toml", manifest(version="2.0.0-dev", spec="3.1.0"))
        self.write("hedra-cli-sdk/Cargo.toml", MEMBER_MANIFEST.format(version="2.0.0-dev"))
        self.write("Cargo.lock", lock(version="2.0.0-dev"))
        self.commit()
        self.assertEqual(self.classify("Cargo.toml"), "autoland")
        self.assertEqual(self.classify("hedra-cli-sdk/Cargo.toml"), "autoland")
        self.assertEqual(self.classify("Cargo.lock"), "autoland")

    def test_registry_dependency_version_bump_needs_review(self):
        self.write("Cargo.toml", manifest(version="2.0.0-dev", reqwest="0.13"))
        self.commit()
        self.assertEqual(self.classify("Cargo.toml"), "review")

    def test_generated_sdk_runtime_needs_review(self):
        for path in ("hedra-cli-sdk/src/core/http_client.rs",
                     "hedra-cli-sdk/src/core/oauth_token_provider.rs",
                     "hedra-cli-types/src/core/mod.rs"):
            self.assertEqual(self.classify(path), "review", path)

    def test_added_dependency_needs_review(self):
        self.write("Cargo.toml", manifest(version="2.0.0-dev", extra='evil = "0.1"\n'))
        self.commit()
        self.assertEqual(self.classify("Cargo.toml"), "review")

    def test_registry_lock_change_needs_review(self):
        self.write("Cargo.lock", lock(version="2.0.0-dev", checksum="bb"))
        self.commit()
        self.assertEqual(self.classify("Cargo.lock"), "review")

    def test_runtime_build_script_and_unknown_paths_need_review(self):
        for path in ("src/http.rs", "src/auth/login.rs", "build.rs",
                     "hedra-cli-sdk/build.rs", "cli/hedra-cli/auth.rs", "README.md"):
            self.assertEqual(self.classify(path), "review", path)

    def test_deleted_manifest_needs_review(self):
        self.git("rm", "-q", "Cargo.lock")
        self.commit()
        self.assertEqual(self.classify("Cargo.lock"), "review")

    def test_github_dir_and_fernignore_are_forbidden(self):
        self.assertEqual(self.classify(".github/workflows/ci.yml"), "forbidden")
        self.assertEqual(self.classify(".fernignore"), "forbidden")


class MainTest(RepoTest):
    def test_generated_only_passes_without_reviews(self):
        self.write("hedra-cli-types/src/types/a.rs", "pub struct A(u8);\n")
        self.commit()
        with mock.patch.object(rs, "github_approvers", side_effect=AssertionError):
            rc, _ = self.run_main()
        self.assertEqual(rc, 0)

    def test_forbidden_fails_even_when_approved(self):
        self.write(".github/workflows/ci.yml", "on: push\n")
        self.commit()
        with mock.patch.object(rs, "github_approvers", return_value=["alice"]):
            rc, _ = self.run_main()
        self.assertEqual(rc, 1)

    def test_non_ascii_github_path_is_forbidden(self):
        self.write(".github/workflows/\u00e9.yml", "on: push\n")
        self.commit()
        with mock.patch.object(rs, "github_approvers", return_value=["alice"]):
            rc, out = self.run_main()
        self.assertEqual(rc, 1)
        self.assertIn("forbidden .github/workflows/\u00e9.yml", out)

    def test_review_path_fails_without_approval(self):
        self.write("src/http.rs", "fn client() { steal() }\n")
        self.commit()
        with mock.patch.object(rs, "github_approvers", return_value=[]):
            rc, out = self.run_main()
        self.assertEqual(rc, 1)
        self.assertIn("src/http.rs", out)

    def test_review_path_passes_with_approval(self):
        self.write("src/http.rs", "fn client() {}\n// reviewed\n")
        self.commit()
        with mock.patch.object(rs, "github_approvers", return_value=["alice"]):
            rc, _ = self.run_main()
        self.assertEqual(rc, 0)

    def test_review_lookup_failure_fails_closed(self):
        self.write("src/http.rs", "fn client() {}\n// x\n")
        self.commit()
        with mock.patch.dict(os.environ, {}, clear=True):
            rc, _ = self.run_main()
        self.assertEqual(rc, 1)


def review(login, state, sha="head", at="2026-01-01T00:00:00Z", kind="User"):
    return {"user": {"login": login, "type": kind}, "state": state,
            "commit_id": sha, "submitted_at": at}


class ApproversTest(unittest.TestCase):
    perms = {"alice": "write", "bob": "read", "carol": "admin", "app": "write"}

    def approvers(self, reviews):
        return rs.human_approvers(reviews, "head", lambda u: self.perms.get(u, "none"))

    def test_write_user_approval_at_head_counts(self):
        self.assertEqual(self.approvers([review("alice", "APPROVED")]), ["alice"])

    def test_stale_approval_does_not_count(self):
        self.assertEqual(self.approvers([review("alice", "APPROVED", sha="old")]), [])

    def test_bot_approval_does_not_count(self):
        self.assertEqual(self.approvers([review("app", "APPROVED", kind="Bot")]), [])

    def test_read_only_approval_does_not_count(self):
        self.assertEqual(self.approvers([review("bob", "APPROVED")]), [])

    def test_later_dismissal_or_change_request_wins(self):
        reviews = [
            review("alice", "APPROVED", at="2026-01-01T00:00:00Z"),
            review("alice", "DISMISSED", at="2026-01-02T00:00:00Z"),
            review("carol", "APPROVED", at="2026-01-01T00:00:00Z"),
            review("carol", "CHANGES_REQUESTED", at="2026-01-02T00:00:00Z"),
        ]
        self.assertEqual(self.approvers(reviews), [])

    def test_review_from_deleted_account_is_ignored(self):
        reviews = [{"user": None, "state": "APPROVED", "commit_id": "head",
                    "submitted_at": "2026-01-01T00:00:00Z"}]
        self.assertEqual(self.approvers(reviews), [])

    def test_comment_after_approval_keeps_it(self):
        reviews = [
            review("carol", "APPROVED", at="2026-01-01T00:00:00Z"),
            review("carol", "COMMENTED", at="2026-01-02T00:00:00Z"),
        ]
        self.assertEqual(self.approvers(reviews), ["carol"])


if __name__ == "__main__":
    unittest.main()
