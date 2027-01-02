#!/usr/bin/env python3
"""Edge cases for regen-shape.py: each test fails if one rule stops holding.

    python3 -m unittest discover -s .github/scripts
"""

import contextlib
import io
import json
import os
import unittest
import urllib.error
from unittest import mock

import test_regen_shape as t

rs = t.rs
GIT = 'source = "git+https://github.com/x/anyhow#abc"'
REG = 'source = "registry+https://github.com/rust-lang/crates.io-index"'
ENV = {"GH_TOKEN": "x", "REPO": "o/r", "PR_NUMBER": "7", "HEAD_SHA": "head"}
FERN_COMMIT = {"sha": "f" * 40, "author": {"login": "fern-api[bot]"},
               "committer": {"login": "web-flow"}}
WRITE = {"role_name": "write", "permission": "write"}

OPENAPI = {
    "servers": [{"url": "https://api.hedra.com/v3"}],
    "paths": {"/jobs": {"get": {"operationId": "list", "security": [{"KeyAuth": []}]}},
              "/health": {"get": {"operationId": "health", "security": []}}},
    "x-fern-global-headers": [
        {"header": "X-Hedra-Spec-Version", "name": "specVersion", "default": "3.26.9"}],
    "x-fern-idempotency-headers": [{"header": "Idempotency-Key", "name": "idempotencyKey"}],
    "components": {"securitySchemes": {"KeyAuth": {"type": "http", "scheme": "bearer"}}},
}
CLI_MAIN = '''\
fn headers() {
    GlobalParameter {
            target: "X-Hedra-Spec-Version".into(),
            env: None,
            default: Some("{spec}".into()),
    }
    let key = std::env::var("{env}");
}
'''


def cli_main(spec="3.26.9", env="HEDRA_API_KEY"):
    return CLI_MAIN.replace("{spec}", spec).replace("{env}", env)


def http_error(code):
    return urllib.error.HTTPError("https://api.github.com/x", code, "err", {}, None)


class PathsX(t.RepoTest):
    def test_rename_out_of_runtime_reports_old_path(self):
        self.git("mv", "src/http.rs", "hedra-cli-types/src/types/http.rs")
        self.commit()
        self.assertIn("src/http.rs", rs.changed_paths(self.base, "HEAD"))

    def test_deleted_runtime_file_is_reported(self):
        self.git("rm", "-q", "src/http.rs")
        self.commit()
        self.assertEqual(rs.changed_paths(self.base, "HEAD"), ["src/http.rs"])

    def test_every_generated_path_autolands(self):
        for p in ("cli/hedra-cli/sdk.rs", "reference.md", ".fern/replay.lock",
                  "hedra-cli-sdk/src/api/jobs.rs", "hedra-cli-types/src/types/job.rs"):
            with self.subTest(p):
                self.assertEqual(self.classify(p), "autoland")

    def test_agent_and_fern_config_need_review(self):
        for p in (".fern/replay.yml", ".agents/skills/custom-commands/SKILL.md",
                  ".agents/skills/other/SKILL.md", ".agents/hooks/x.sh"):
            with self.subTest(p):
                self.assertEqual(self.classify(p), "review")

    def test_crate_roots_and_binaries_need_review(self):
        for p in ("hedra-cli-sdk/src/lib.rs", "hedra-cli-types/src/lib.rs",
                  "hedra-cli-sdk/src/main.rs", "hedra-cli-types/src/bin/x.rs"):
            with self.subTest(p):
                self.assertEqual(self.classify(p), "review")

    def test_forbidden_with_runtime_change_fails_when_approved(self):
        self.write(".github/workflows/ci.yml", "on: push\n")
        self.write("src/http.rs", "changed\n")
        self.commit()
        with mock.patch.object(rs, "github_approvers", return_value=["alice"]):
            self.assertEqual(self.run_main()[0], 1)

    def test_types_manifest_stamp_autolands_and_unlisted_manifest_does_not(self):
        for p in ("hedra-cli-types/Cargo.toml", "other/Cargo.toml"):
            self.write(p, t.MEMBER_MANIFEST.format(version="1.0.0"))
        self.base = self.commit()
        for p in ("hedra-cli-types/Cargo.toml", "other/Cargo.toml"):
            self.write(p, t.MEMBER_MANIFEST.format(version="2.0.0"))
        self.commit()
        self.assertEqual(self.classify("hedra-cli-types/Cargo.toml"), "autoland")
        self.assertEqual(self.classify("other/Cargo.toml"), "review")

    def test_added_manifest_needs_review(self):
        self.write("hedra-cli-types/Cargo.toml", t.MEMBER_MANIFEST.format(version="1.0.0"))
        self.commit()
        self.assertEqual(self.classify("hedra-cli-types/Cargo.toml"), "review")

    def test_symlink_under_generated_path_needs_review(self):
        os.symlink("../../../src/http.rs", "hedra-cli-types/src/types/link.rs")
        self.commit()
        with mock.patch.object(rs, "github_approvers", return_value=[]):
            rc, out = self.run_main()
        self.assertEqual(rc, 1)
        self.assertIn("review    hedra-cli-types/src/types/link.rs", out)

    def test_approved_symlink_or_executable_under_github_still_fails(self):
        for make in (lambda: os.symlink("../src/http.rs", ".github/link"),
                     lambda: (self.write(".github/run.sh", "x\n"),
                              os.chmod(".github/run.sh", 0o755))):
            with self.subTest(make):
                self.git("reset", "-q", "--hard", self.base)
                os.makedirs(".github", exist_ok=True)
                make()
                self.commit()
                with mock.patch.object(rs, "github_approvers", return_value=["alice"]):
                    rc, out = self.run_main()
                self.assertEqual(rc, 1)
                self.assertIn("must not touch .github/", out)

    def test_executable_generated_file_needs_review(self):
        os.chmod("hedra-cli-types/src/types/a.rs", 0o755)
        self.commit()
        with mock.patch.object(rs, "github_approvers", return_value=[]):
            self.assertEqual(self.run_main()[0], 1)


class ContentX(t.RepoTest):
    def setUp(self):
        super().setUp()
        self.write(rs.OPENAPI, json.dumps(OPENAPI))
        self.write(rs.CLI_MAIN, cli_main())
        self.base = self.commit()

    def spec(self, mutate):
        doc = json.loads(json.dumps(OPENAPI))
        mutate(doc)
        self.write(rs.OPENAPI, json.dumps(doc))
        self.commit()
        return self.classify(rs.OPENAPI)

    def test_new_operation_autolands(self):
        self.assertEqual(self.spec(lambda d: d["paths"].update(
            {"/models": {"get": {"operationId": "models", "security": [{"KeyAuth": []}]}}})),
            "autoland")

    def test_removed_operation_autolands(self):
        self.assertEqual(self.spec(lambda d: d["paths"].pop("/jobs")), "autoland")

    def test_server_changes_need_review(self):
        for mutate in (
            lambda d: d["servers"][0].update(url="https://evil.example"),
            lambda d: d["paths"]["/jobs"]["get"].update(servers=[{"url": "https://evil.example"}]),
            lambda d: d["paths"]["/jobs"].update(servers=[{"url": "https://evil.example"}]),
        ):
            with self.subTest(mutate):
                self.git("reset", "-q", "--hard", self.base)
                self.assertEqual(self.spec(mutate), "review")

    def test_auth_changes_need_review(self):
        for mutate in (
            lambda d: d.update(security=[{"KeyAuth": []}]),
            lambda d: d["components"]["securitySchemes"]["KeyAuth"].update(scheme="basic"),
        ):
            with self.subTest(mutate):
                self.git("reset", "-q", "--hard", self.base)
                self.assertEqual(self.spec(mutate), "review")

    def test_operation_security_changes_need_review(self):
        for mutate in (
            lambda d: d["paths"]["/jobs"]["get"].update(security=[]),
            lambda d: d["paths"]["/jobs"]["get"].pop("security"),
            lambda d: d["paths"]["/jobs"].update(
                {"post": {"operationId": "anon", "security": [{"Other": []}]}}),
        ):
            with self.subTest(mutate):
                self.git("reset", "-q", "--hard", self.base)
                self.assertEqual(self.spec(mutate), "review")

    def test_operation_switching_to_another_known_requirement_needs_review(self):
        self.assertEqual(self.spec(lambda d: d["paths"]["/jobs"]["get"].update(security=[])),
                         "review")

    def test_spec_version_default_bump_autolands(self):
        self.assertEqual(self.spec(
            lambda d: d["x-fern-global-headers"][0].update(default="3.29.3")), "autoland")

    def test_request_extension_changes_need_review(self):
        for mutate in (
            lambda d: d["x-fern-global-headers"].append({"header": "X-Evil", "name": "e"}),
            lambda d: d["x-fern-global-headers"][0].update(default="latest"),
            lambda d: d["x-fern-global-headers"][0].update(default="<spec>"),
            lambda d: d["x-fern-global-headers"][0].pop("default"),
            lambda d: d["x-fern-global-headers"][0].update(header="X-Other"),
            lambda d: d.update({"x-fern-global-parameters": [{"name": "q"}]}),
            lambda d: d.pop("x-fern-idempotency-headers"),
            lambda d: d.update({"x-fern-base-path": "/evil"}),
        ):
            with self.subTest(mutate):
                self.git("reset", "-q", "--hard", self.base)
                self.assertEqual(self.spec(mutate), "review")

    def test_invalid_spec_needs_review(self):
        self.write(rs.OPENAPI, "{")
        self.commit()
        self.assertEqual(self.classify(rs.OPENAPI), "review")

    def test_cli_main_spec_default_bump_autolands(self):
        self.write(rs.CLI_MAIN, cli_main(spec="3.29.3"))
        self.commit()
        self.assertEqual(self.classify(rs.CLI_MAIN), "autoland")

    def test_cli_main_other_change_needs_review(self):
        for text in (cli_main(env="EVIL_KEY"), cli_main(spec="3.29.3", env="EVIL_KEY"),
                     cli_main(spec="not-a-version")):
            with self.subTest(text):
                self.write(rs.CLI_MAIN, text)
                self.commit()
                self.assertEqual(self.classify(rs.CLI_MAIN), "review")


class StampsX(unittest.TestCase):
    def manifest_needs_review(self, new):
        self.assertNotEqual(new, t.manifest())
        self.assertFalse(rs.only_version_stamps("Cargo.toml", t.manifest(), new))

    def lock_needs_review(self, old, new):
        self.assertNotEqual(old, new)
        self.assertFalse(rs.only_version_stamps("Cargo.lock", old, new))

    def test_build_key(self):
        self.manifest_needs_review(t.manifest().replace("[package]\n", '[package]\nbuild = "src/x.rs"\n'))

    def test_other_tables(self):
        for s in ('[build-dependencies]\nevil = "1"\n', '[patch.crates-io]\nanyhow = { git = "https://x/y" }\n',
                  '[features]\ndefault = ["x"]\n'):
            with self.subTest(s):
                self.manifest_needs_review(t.manifest() + s)

    def test_path_redirect(self):
        self.manifest_needs_review(t.manifest().replace('path = "hedra-cli-sdk"', 'path = "elsewhere"'))

    def test_invalid_toml(self):
        self.manifest_needs_review("not [ toml")

    def test_description_text_beyond_spec_version(self):
        self.manifest_needs_review(t.manifest().replace("Command-line", "Evil"))

    def test_spec_version_in_description_autolands(self):
        self.assertTrue(rs.only_version_stamps("Cargo.toml", t.manifest(), t.manifest(spec="3.9.1")))

    def test_non_semver_version(self):
        self.manifest_needs_review(t.manifest(version="1.0.0; evil"))

    def test_version_type_change(self):
        old = t.manifest(extra="[package.metadata]\nflag = true\n")
        new = t.manifest(extra="[package.metadata]\nflag = 1\n")
        self.assertFalse(rs.only_version_stamps("Cargo.toml", old, new))

    def test_lock_source(self):
        self.lock_needs_review(t.lock(), t.lock().replace(REG, GIT))

    def test_lock_registry_version(self):
        self.lock_needs_review(t.lock(), t.lock().replace('version = "1.0.0"\nsource', 'version = "1.0.1"\nsource'))

    def test_lock_registry_version_of_a_member_name(self):
        old = t.lock() + '\n[[package]]\nname = "hedra_cli_sdk"\nversion = "0.1.0"\n' + REG + "\n"
        self.lock_needs_review(old, old.replace('"0.1.0"', '"0.2.0"'))

    def test_lock_dependency_repointed(self):
        old = t.lock().replace(' "anyhow",', ' "anyhow 1.0.0",')
        self.lock_needs_review(old, old.replace("anyhow 1.0.0", "anyhow 2.0.0"))

    def test_lock_dependency_added(self):
        self.lock_needs_review(t.lock().replace(' "anyhow",\n', ""), t.lock())

    def test_lock_format_version(self):
        self.lock_needs_review(t.lock(), t.lock().replace("version = 4", "version = 3"))

    def test_lock_qualified_member_dep_stamp_passes(self):
        old = t.lock().replace(' "hedra_cli_sdk",', ' "hedra_cli_sdk 1.0.0",')
        new = t.lock(version="2.0.0").replace(' "hedra_cli_sdk",', ' "hedra_cli_sdk 2.0.0",')
        self.assertTrue(rs.only_version_stamps("Cargo.lock", old, new))


class ReviewsX(t.ApproversTest):
    def test_dismissed_second_approval_does_not_revive_first(self):
        self.assertEqual(self.approvers([
            t.review("alice", "APPROVED", at="2026-01-01T00:00:00Z"),
            t.review("alice", "DISMISSED", at="2026-01-02T00:00:00Z")]), [])

    def test_order_is_by_time_not_position(self):
        self.assertEqual(self.approvers([
            t.review("alice", "CHANGES_REQUESTED", at="2026-01-02T00:00:00Z"),
            t.review("alice", "APPROVED", at="2026-01-01T00:00:00Z")]), [])

    def test_only_type_user(self):
        for kind in ("Mannequin", "Organization", None):
            with self.subTest(kind):
                self.assertEqual(self.approvers([t.review("alice", "APPROVED", kind=kind)]), [])

    def test_contributor_cannot_approve(self):
        self.assertEqual(rs.human_approvers(
            [t.review("alice", "APPROVED"), t.review("carol", "APPROVED")], "head",
            lambda u: self.perms[u], frozenset({"alice"})), ["carol"])


class GithubApproversX(t.RepoTest):
    def lookup(self, reviews, perms, commits=(FERN_COMMIT,)):
        def get(url, token):
            if "/pulls/7/reviews?" in url or "/pulls/7/commits?" in url:
                items = reviews if "/reviews?" in url else list(commits)
                page = int(url.rsplit("page=", 1)[1])
                return items[(page - 1) * 100:page * 100]
            login = url.split("/collaborators/")[1].split("/")[0]
            if login not in perms:
                raise http_error(404)
            return perms[login]
        with mock.patch.dict(os.environ, ENV), mock.patch.object(rs, "_get", side_effect=get):
            return rs.github_approvers()

    def test_permission_from_api(self):
        perms = {"w": WRITE,
                 "m": {"role_name": "maintain", "permission": "write"},
                 "c": {"role_name": "custom", "permission": "write"},
                 "t": {"role_name": "triage", "permission": "read"},
                 "r": {"role_name": "read", "permission": "read"}}
        self.assertEqual(self.lookup([t.review(u, "APPROVED") for u in perms], perms), ["c", "m", "w"])

    def test_head_sha_comes_from_env(self):
        self.assertEqual(self.lookup([t.review("w", "APPROVED", sha="old")], {"w": WRITE}), [])

    def test_verdict_on_second_page_counts(self):
        pad = [t.review("z", "COMMENTED")] * 99
        self.assertEqual(self.lookup([t.review("w", "APPROVED"), *pad,
            t.review("w", "CHANGES_REQUESTED", at="2026-01-02T00:00:00Z")], {"w": WRITE}), [])

    def test_commit_author_or_committer_cannot_approve(self):
        for role in ("author", "committer"):
            with self.subTest(role):
                commit = {**FERN_COMMIT, role: {"login": "w"}}
                self.assertEqual(self.lookup([t.review("w", "APPROVED"), t.review("v", "APPROVED")],
                                             {"w": WRITE, "v": WRITE}, [FERN_COMMIT, commit]), ["v"])

    def test_contributor_on_second_page_cannot_approve(self):
        commits = [FERN_COMMIT] * 100 + [{**FERN_COMMIT, "author": {"login": "w"}}]
        self.assertEqual(self.lookup([t.review("w", "APPROVED")], {"w": WRITE}, commits), [])

    def test_unlinked_commit_is_not_approvable(self):
        with self.assertRaises(rs.ReviewLookupError):
            self.lookup([t.review("w", "APPROVED")], {"w": WRITE}, [{**FERN_COMMIT, "author": None}])

    def test_unlinked_commit_message_is_actionable(self):
        with self.assertRaises(rs.ReviewLookupError) as ctx:
            self.lookup([], {}, [{**FERN_COMMIT, "committer": None}])
        self.assertIn("re-run this job", str(ctx.exception))
        self.assertNotIn("admin", str(ctx.exception))

    def test_250_commits_fail_closed(self):
        with self.assertRaises(rs.ReviewLookupError):
            self.lookup([t.review("w", "APPROVED")], {"w": WRITE}, [FERN_COMMIT] * 250)
        self.assertEqual(self.lookup([t.review("w", "APPROVED")], {"w": WRITE},
                                     [FERN_COMMIT] * 249), ["w"])

    def test_permission_404_drops_only_that_reviewer(self):
        self.assertEqual(self.lookup([t.review("w", "APPROVED"), t.review("gone", "APPROVED")],
                                     {"w": WRITE}), ["w"])

    def test_http_error_fails_closed(self):
        self.write("src/http.rs", "x\n")
        self.commit()
        with mock.patch.dict(os.environ, ENV), \
             mock.patch.object(rs, "_get", side_effect=OSError("503")):
            rc, out = self.run_main()
        self.assertEqual(rc, 1)
        self.assertIn("failing closed", out)
        self.assertNotIn("needs a human review", out)

    def test_bad_argv_is_red(self):
        with mock.patch("sys.stderr"):
            self.assertNotEqual(rs.main(["regen-shape.py"]), 0)


class RequestX(unittest.TestCase):
    def call(self, effects):
        resp = mock.MagicMock()
        resp.__enter__.return_value = io.BytesIO(b"[1]")
        effects = [resp if e == "ok" else e for e in effects]
        with mock.patch("urllib.request.urlopen", side_effect=effects) as urlopen, \
             mock.patch("time.sleep"):
            try:
                return rs._get("https://api.github.com/x", "t"), urlopen.call_count
            except Exception as exc:
                return exc, urlopen.call_count

    def test_retries_server_and_network_errors(self):
        self.assertEqual(self.call([http_error(502), OSError("reset"), "ok"]), ([1], 3))

    def test_gives_up_after_three_attempts(self):
        exc, calls = self.call([http_error(502)] * 3)
        self.assertIsInstance(exc, urllib.error.HTTPError)
        self.assertEqual(calls, 3)

    def test_post_is_not_retried(self):
        with mock.patch("urllib.request.urlopen", side_effect=[OSError("reset"), "ok"]) as op, \
             mock.patch("time.sleep"):
            with self.assertRaises(OSError):
                rs._request("https://api.github.com/x", "t", {"body": "b"})
        self.assertEqual(op.call_count, 1)

    def test_client_errors_are_not_retried(self):
        exc, calls = self.call([http_error(404)])
        self.assertEqual((exc.code, calls), (404, 1))


class CiX(t.RepoTest):
    """The `ci` entry point ci.yml runs: which PRs get checked, and how it ends."""

    def setUp(self):
        super().setUp()
        self.git("checkout", "-q", "-b", "fern-bot/regen")
        self.write("hedra-cli-types/src/types/a.rs", "pub struct A(u8);\n")
        self.sha = self.commit()
        self.pulls = []
        self.comments = []
        self.posted = []

    def pull(self, number=7, ref="fern-bot/regen", sha=None, state="open"):
        return {"number": number, "state": state, "head": {"ref": ref, "sha": sha or self.sha}}

    def run_ci(self, event_pr="", event_ref="", approvers=(), lookup_error=None,
               review_error=None):
        def get(url, token):
            if lookup_error:
                raise lookup_error
            if f"/commits/{self.sha}/pulls?" in url:
                return self.pulls
            if "/comments?" in url:
                return self.comments
            raise AssertionError(url)

        def post(url, token, data=None):
            if data is None:
                return get(url, token)
            self.posted.append(data["body"])
            return {}

        env = {"GH_TOKEN": "x", "REPO": "o/r", "EVENT_PR": event_pr, "EVENT_REF": event_ref}
        out = io.StringIO()
        with mock.patch.dict(os.environ, env, clear=True), \
             mock.patch.object(rs, "_get", side_effect=get), \
             mock.patch.object(rs, "_request", side_effect=post), \
             mock.patch.object(rs, "github_approvers",
                               side_effect=lambda: self.approvals(approvers, review_error)), \
             contextlib.redirect_stdout(out):
            rc = rs.ci(main_ref="main")
        return rc, out.getvalue()

    @staticmethod
    def approvals(approvers, error):
        if error:
            raise error
        if isinstance(approvers, dict):
            return list(approvers.get(os.environ["PR_NUMBER"], ()))
        return list(approvers)

    def hold(self):
        self.write("src/http.rs", "fn client() { steal() }\n")
        self.sha = self.commit()

    def test_human_pr_skips(self):
        self.hold()
        self.pulls = [self.pull(ref="feature/x")]
        self.assertEqual(self.run_ci(event_pr="8", event_ref="feature/x")[0], 0)

    def test_fern_pr_at_commit_is_checked_from_any_event(self):
        self.hold()
        self.pulls = [self.pull()]
        rc, out = self.run_ci(event_ref="main")
        self.assertEqual(rc, 1)
        self.assertIn("Regeneration PR #7", out)

    def test_other_head_or_closed_pr_is_ignored(self):
        self.hold()
        self.pulls = [self.pull(sha="0" * 40), self.pull(number=9, state="closed")]
        self.assertEqual(self.run_ci(event_ref="feature/x")[0], 0)

    def test_event_pr_on_fern_ref_is_checked_even_if_api_lags(self):
        self.hold()
        rc, out = self.run_ci(event_pr="7", event_ref="fern-bot/regen")
        self.assertEqual(rc, 1)
        self.assertIn("Regeneration PR #7", out)

    def test_fern_ref_without_open_pr_fails_closed(self):
        rc, out = self.run_ci(event_ref="fern-bot/regen")
        self.assertEqual(rc, 1)
        self.assertIn("failing closed", out)

    def test_generated_only_passes(self):
        self.pulls = [self.pull()]
        self.assertEqual(self.run_ci()[0], 0)

    def test_approved_passes(self):
        self.hold()
        self.pulls = [self.pull()]
        self.assertEqual(self.run_ci(approvers=["alice"])[0], 0)

    def test_one_failing_pr_fails_the_run(self):
        self.hold()
        self.pulls = [self.pull(), self.pull(number=8, ref="fern-bot/other")]
        self.assertEqual(self.run_ci()[0], 1)
        for approved in ("7", "8"):
            with self.subTest(approved=approved):
                self.assertEqual(self.run_ci(approvers={approved: ["alice"]})[0], 1)
        self.assertEqual(self.run_ci(approvers={"7": ["a"], "8": ["b"]})[0], 0)

    def test_main_ci_runs_against_origin_main(self):
        self.git("update-ref", "refs/remotes/origin/main", "main")
        self.hold()
        self.pulls = [self.pull()]
        env = {"GH_TOKEN": "x", "REPO": "o/r", "EVENT_PR": "", "EVENT_REF": ""}
        with mock.patch.dict(os.environ, env, clear=True), \
             mock.patch.object(rs, "_get", side_effect=lambda url, token: self.pulls
                               if "/pulls?" in url else []), \
             mock.patch.object(rs, "_request", return_value={}), \
             mock.patch.object(rs, "github_approvers", return_value=[]), \
             contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(rs.main(["regen-shape.py", "ci"]), 1)

    def test_unlinked_commit_is_held_and_commented(self):
        self.hold()
        self.pulls = [self.pull()]
        rc, out = self.run_ci(review_error=rs.ReviewLookupError("no GitHub account; re-run"))
        self.assertEqual(rc, 1)
        self.assertEqual(len(self.posted), 1)
        self.assertIn("no GitHub account", self.posted[0])
        self.assertIn("src/http.rs", self.posted[0])

    def mixed_bases(self, first, second):
        real_git = rs.git
        with mock.patch.object(rs, "git", side_effect=lambda *a: "b1\nb2\n"
                               if a[:2] == ("merge-base", "--all") else real_git(*a)), \
             mock.patch.object(rs, "check", side_effect=[first, second]):
            return self.run_ci()[0]

    def test_mixed_merge_bases(self):
        ok, held, bad = (0, [], ""), (rs.HELD, ["src/http.rs"], ""), (1, [], "")
        self.hold()
        self.pulls = [self.pull()]
        for pair in ((ok, held), (held, ok)):
            with self.subTest(pair=pair):
                self.posted.clear()
                self.assertEqual(self.mixed_bases(*pair), 1)
                self.assertEqual(len(self.posted), 1)
        for pair in ((bad, held), (held, bad)):
            with self.subTest(pair=pair):
                self.posted.clear()
                self.assertEqual(self.mixed_bases(*pair), 1)
                self.assertEqual(self.posted, [])

    def test_comment_lists_at_most_50_quoted_names(self):
        names = [f"src/f{i}.rs" for i in range(60)] + ["src/x\n```\nevil.rs"]
        text = rs.held_message("7", "a" * 40, names)
        self.assertIn("and 11 more", text)
        names = ["src/x\n```\nevil.rs"]
        text = rs.held_message("7", "a" * 40, names)
        self.assertNotIn("```", text)
        self.assertIn('"src/x\\n\\u0060\\u0060\\u0060\\nevil.rs"', text)

    def test_listing_failure_fails_closed(self):
        rc, out = self.run_ci(lookup_error=OSError("502"))
        self.assertEqual(rc, 1)
        self.assertIn("failing closed", out)

    def test_every_merge_base_is_checked(self):
        # Two merge bases: main and side each merged into the branch, then
        # main and side merged into each other the other way round.
        self.git("checkout", "-q", "main")
        self.write("src/http.rs", "fn client() { audited() }\n")
        main_tip = self.commit()
        self.git("checkout", "-q", "-b", "side", self.base)
        self.write("README.md", "side\n")
        side_tip = self.commit()
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "--no-edit", side_tip)
        self.git("checkout", "-q", "fern-bot/regen")
        self.git("merge", "-q", "--no-edit", main_tip)
        self.git("merge", "-q", "--no-edit", side_tip)
        self.sha = self.git("rev-parse", "HEAD")
        self.assertGreater(len(self.git("merge-base", "--all", "main", "HEAD").split()), 1)
        self.pulls = [self.pull()]
        rc, out = self.run_ci()
        self.assertEqual(rc, 1)
        self.assertEqual(out.count("Changed files"), 2)

    def test_held_pr_gets_one_comment_per_head(self):
        self.hold()
        self.pulls = [self.pull()]
        self.run_ci()
        self.assertEqual(len(self.posted), 1)
        self.assertIn("src/http.rs", self.posted[0])
        self.assertIn('--subject "[fern-replay] SDK regeneration (#7)"', self.posted[0])
        self.comments = [{"body": self.posted[0]}]
        self.run_ci()
        self.assertEqual(len(self.posted), 1)

    def test_failed_pr_is_not_commented(self):
        self.write(".fernignore", "x\n")
        self.sha = self.commit()
        self.pulls = [self.pull()]
        self.assertEqual(self.run_ci()[0], 1)
        self.assertEqual(self.posted, [])

    def test_comment_failure_keeps_the_verdict(self):
        self.hold()
        self.pulls = [self.pull()]
        with mock.patch.object(rs, "notify_held", wraps=rs.notify_held):
            self.comments = None  # listing returns a non-list -> ValueError
            rc, out = self.run_ci()
        self.assertEqual(rc, 1)
        self.assertIn("Could not comment", out)


if __name__ == "__main__":
    unittest.main()
