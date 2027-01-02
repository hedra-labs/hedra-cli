#!/usr/bin/env python3
"""Decide whether a fern-bot/ regeneration PR may land without a human.

Run by the required `regen-shape` job in ci.yml, always from main's copy: the
PR's own copy is part of what is being judged. autoland-regen.yml approves and
auto-merges every fern-api[bot] regeneration, so this decides what may land
unread. Every changed path falls in one of three classes:

  forbidden    .github/ and .fernignore. Always fails; a regeneration has no
               business there, and a PR touching ci.yml could rewrite this very
               check. autoland-regen.yml repeats the refusal from main.
  autoland     The generated API surface (GENERATED below) as plain files;
               openapi0.json while its servers and auth schemes are unchanged;
               main.rs while only the spec-version default moves; and the three
               crate manifests and Cargo.lock when the only change is a semver
               version stamp or the description's `API spec X.Y.Z`.
  review       Everything else: the vendored runtime (src/ and the generated
               crates' src/core/, which carry HTTP, TLS and auth), the crate
               roots and any extra binary target, the agent skill, hand-written
               CLI files, a build.rs, a symlink or submodule, any other manifest
               or lockfile change. Passes only once someone with write access
               who has no commit on the PR has approved its current head.

Generated code under the allowlist (e.g. src/api/) can still carry any Rust;
this check trusts the generator for it and only keeps hand-made or
security-relevant changes from landing unread.

Usage:
  regen-shape.py ci             Check every open fern-bot/ PR whose head is HEAD
                                against each merge base with origin/main.
                                Env: GH_TOKEN, REPO, EVENT_PR, EVENT_REF.
  regen-shape.py <base> <head>  Check one diff. Env for the review lookup:
                                GH_TOKEN, REPO, PR_NUMBER, HEAD_SHA.
"""

from __future__ import annotations

import fnmatch
import http.client
import json
import os
import re
import subprocess
import sys
import time
import tomllib
import urllib.error
import urllib.request
from collections.abc import Callable
from enum import StrEnum
from typing import Any

FORBIDDEN = (".github/*", ".fernignore")

# The crate directories below also appear in .github/scripts/crate-layout.sh,
# the file that names them; a rename updates both.
#
# Generated, but a human reads them: the request runtime (HTTP client, OAuth
# token handling), the crate roots that choose which modules are compiled, and
# any extra binary target (it would ship as a new dist app). Checked before
# GENERATED.
RUNTIME = (
    "hedra-cli-sdk/src/core/*",
    "hedra-cli-types/src/core/*",
    "hedra-cli-sdk/src/lib.rs",
    "hedra-cli-types/src/lib.rs",
    "hedra-cli-sdk/src/main.rs",
    "hedra-cli-types/src/main.rs",
    "hedra-cli-sdk/src/bin/*",
    "hedra-cli-types/src/bin/*",
)

# Paths only the generator writes. Derived from every `[fern-generated] Update
# SDK` commit and every regeneration merge on main. Anything the generator also
# emits but a human owns (README.md, LICENSE, the vendored runtime) stays off.
GENERATED = (
    "hedra-cli-sdk/src/*",
    "hedra-cli-types/src/*",
    "cli/hedra-cli/sdk.rs",
    "reference.md",
    ".fern/replay.lock",
)

OPENAPI = "cli/hedra-cli/openapi0.json"
CLI_MAIN = "cli/hedra-cli/main.rs"
MANIFESTS = ("Cargo.toml", "hedra-cli-sdk/Cargo.toml", "hedra-cli-types/Cargo.toml")
LOCKFILE = "Cargo.lock"

# Plain file before and after (000000: absent on that side).
PLAIN_MODES = {"100644", "000000"}

SEMVER = r"\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?"
SPEC_IN_DESCRIPTION = re.compile(rf"API spec {SEMVER}")
SPEC_VERSION_DEFAULT = re.compile(
    rf'(target: "X-Hedra-Spec-Version"\.into\(\),\s*env: None,\s*default: Some\("){SEMVER}("\.into\(\)\))'
)

WRITE_PERMISSIONS = {"admin", "maintain", "write"}
PAGE_SIZE = 100
API_TIMEOUT_SECONDS = 30
API_ATTEMPTS = 3
API_RETRY_SECONDS = 2
HELD_MARKER = "<!-- regen-shape:held -->"
MAX_PR_COMMITS = 250
MAX_LISTED_FILES = 50


class PathClass(StrEnum):
    FORBIDDEN = "forbidden"
    AUTOLAND = "autoland"
    REVIEW = "review"


class ReviewLookupError(Exception):
    pass


def matches(path: str, patterns: tuple[str, ...]) -> bool:
    # fnmatch's `*` crosses `/`, so "dir/*" covers the whole subtree.
    return any(fnmatch.fnmatchcase(path, p) for p in patterns)


def git(*args: str) -> str:
    return subprocess.run(
        ["git", *args], check=True, stdout=subprocess.PIPE, text=True
    ).stdout


def changed_modes(base: str, head: str) -> dict[str, tuple[str, str]]:
    # -z: raw names; without it git C-quotes non-ASCII paths, which then miss
    # every pattern. Records are ":old new oldsha newsha status\0path\0".
    fields = git("diff", "--raw", "-z", "--no-renames", base, head).split("\0")
    modes = {}
    for meta, path in zip(fields[0::2], fields[1::2]):
        old, new = meta.lstrip(":").split(" ")[:2]
        modes[path] = (old, new)
    return modes


def changed_paths(base: str, head: str) -> list[str]:
    return list(changed_modes(base, head))


def file_at(rev: str, path: str) -> str | None:
    proc = subprocess.run(
        ["git", "show", f"{rev}:{path}"],
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        text=True,
    )
    return proc.stdout if proc.returncode == 0 else None


def _is_semver(value: Any) -> bool:
    return isinstance(value, str) and re.fullmatch(SEMVER, value) is not None


def drop_member_dep_versions(node: Any) -> Any:
    if isinstance(node, dict):
        out = {k: drop_member_dep_versions(v) for k, v in node.items()}
        if "path" in out and _is_semver(out.get("version")):
            out.pop("version")
        return out
    if isinstance(node, list):
        return [drop_member_dep_versions(v) for v in node]
    return node


def normalize_manifest(text: str) -> str:
    doc = tomllib.loads(text)
    package = doc.get("package")
    if isinstance(package, dict):
        if _is_semver(package.get("version")):
            package.pop("version")
        if isinstance(package.get("description"), str):
            package["description"] = SPEC_IN_DESCRIPTION.sub("API spec *", package["description"])
    return json.dumps(drop_member_dep_versions(doc), sort_keys=True)


def normalize_lock(text: str) -> list:
    doc = tomllib.loads(text)
    packages = doc.get("package", [])
    members = {p["name"] for p in packages if "source" not in p}
    out = []
    for p in packages:
        p = dict(p)
        if p["name"] in members and "source" not in p and _is_semver(p.get("version")):
            p.pop("version")
        deps = []
        for d in p.get("dependencies", []):
            name = d.split(" ", 1)[0]
            deps.append(name if name in members else d)
        if "dependencies" in p:
            p["dependencies"] = deps
        out.append(json.dumps(p, sort_keys=True))
    rest = {k: v for k, v in doc.items() if k != "package"}
    return [json.dumps(rest, sort_keys=True), *sorted(out)]


def only_version_stamps(path: str, old: str | None, new: str | None) -> bool:
    if old is None or new is None:
        return False
    normalize = normalize_lock if path == LOCKFILE else normalize_manifest
    try:
        return normalize(old) == normalize(new)
    except (tomllib.TOMLDecodeError, KeyError, TypeError, AttributeError):
        return False


def openapi_trust_surface(text: str) -> tuple[str, dict[str, str]]:
    """Where requests go and how they authenticate. Returns every `servers`
    list, the top-level `security`, `components.securitySchemes` and the
    `x-fern-*` request extensions (which must not change), and each operation's `security` by location (which
    overrides the top-level one in src/openapi/parser.rs)."""
    doc = json.loads(text)
    servers = []
    op_security = {}

    # Locations are JSON key lists: path keys like "/jobs" contain slashes.
    def walk(node: Any, where: list) -> None:
        if isinstance(node, dict):
            for k, v in node.items():
                if k == "servers":
                    servers.append([where, v])
                elif k == "security" and where:
                    op_security[json.dumps(where)] = json.dumps(v, sort_keys=True)
                walk(v, [*where, k])
        elif isinstance(node, list):
            for i, v in enumerate(node):
                walk(v, [*where, i])

    walk(doc, [])

    def request_ext(key: str) -> Any:
        """A spec-root extension that shapes every request, minus the spec
        version default that moves with each regeneration."""
        value = doc.get(key)
        if not isinstance(value, list):
            return value
        # Every entry is tagged, so no literal default can pass for a masked one.
        return [
            ["semver-spec", {k: v for k, v in h.items() if k != "default"}]
            if isinstance(h, dict)
            and h.get("header") == "X-Hedra-Spec-Version"
            and _is_semver(h.get("default"))
            else ["as-is", h]
            for h in value
        ]

    fixed = json.dumps(
        {
            "servers": servers,
            "security": doc.get("security"),
            "securitySchemes": (doc.get("components") or {}).get("securitySchemes"),
            "requests": {
                key: request_ext(key)
                for key in (
                    "x-fern-base-path",
                    "x-fern-global-headers",
                    "x-fern-global-parameters",
                    "x-fern-idempotency-headers",
                )
            },
        },
        sort_keys=True,
    )
    return fixed, op_security


def openapi_routine(old: str, new: str) -> bool:
    """An existing operation keeps its `security` (dropping it falls back to
    the top-level one); a new one may only use a requirement the spec
    already had."""
    old_fixed, old_ops = openapi_trust_surface(old)
    new_fixed, new_ops = openapi_trust_surface(new)
    known = set(old_ops.values())

    def still_there(where: str) -> bool:
        node: Any = json.loads(new)
        for key in json.loads(where):
            if isinstance(node, list) and isinstance(key, int) and key < len(node):
                node = node[key]
            elif isinstance(node, dict) and key in node:
                node = node[key]
            else:
                return False
        return True

    return (
        old_fixed == new_fixed
        and all(
            old_ops[where] == sec if where in old_ops else sec in known
            for where, sec in new_ops.items()
        )
        and not any(still_there(where) for where in old_ops.keys() - new_ops.keys())
    )


def only_routine_change(path: str, old: str | None, new: str | None) -> bool:
    if old is None or new is None:
        return False
    if path == OPENAPI:
        try:
            return openapi_routine(old, new)
        except (ValueError, AttributeError):
            return False
    if path == CLI_MAIN:
        mask = lambda s: SPEC_VERSION_DEFAULT.sub(r"\g<1>*\g<2>", s)  # noqa: E731
        return mask(old) == mask(new)
    return only_version_stamps(path, old, new)


def classify(path: str, base: str, head: str) -> PathClass:
    if matches(path, FORBIDDEN):
        return PathClass.FORBIDDEN
    if matches(path, RUNTIME):
        return PathClass.REVIEW
    if matches(path, GENERATED):
        return PathClass.AUTOLAND
    if path in (OPENAPI, CLI_MAIN, LOCKFILE, *MANIFESTS):
        if only_routine_change(path, file_at(base, path), file_at(head, path)):
            return PathClass.AUTOLAND
    return PathClass.REVIEW


def _request(url: str, token: str, data: dict | None = None) -> Any:
    """GitHub API call. A GET is retried on 5xx and network errors; a POST is
    not, since a lost response may mean it was saved. 4xx raise at once."""
    body = json.dumps(data).encode() if data is not None else None
    req = urllib.request.Request(
        url,
        data=body,
        headers={
            "Authorization": f"Bearer {token}",
            "Accept": "application/vnd.github+json",
            "X-GitHub-Api-Version": "2022-11-28",
        },
    )
    attempts = API_ATTEMPTS if data is None else 1
    for attempt in range(1, attempts + 1):
        try:
            with urllib.request.urlopen(req, timeout=API_TIMEOUT_SECONDS) as resp:
                return json.load(resp)
        except urllib.error.HTTPError as exc:
            if exc.code < 500 or attempt == attempts:
                raise
        except (OSError, http.client.HTTPException):
            if attempt == attempts:
                raise
        time.sleep(API_RETRY_SECONDS * attempt)
    raise AssertionError("unreachable")


def _get(url: str, token: str) -> Any:
    return _request(url, token)


def _get_all(url: str, token: str) -> list:
    items: list = []
    page = 1
    sep = "&" if "?" in url else "?"
    while True:
        batch = _get(f"{url}{sep}per_page={PAGE_SIZE}&page={page}", token)
        if not isinstance(batch, list):
            raise ValueError(f"expected a list from {url}")
        items.extend(batch)
        if len(batch) < PAGE_SIZE:
            return items
        page += 1


def latest_verdict_by_reviewer(reviews: list[dict]) -> dict[str, dict]:
    latest: dict[str, dict] = {}
    for r in sorted(reviews, key=lambda r: r.get("submitted_at") or ""):
        login = (r.get("user") or {}).get("login")
        if login and r.get("state") in ("APPROVED", "CHANGES_REQUESTED", "DISMISSED"):
            latest[login] = r
    return latest


def human_approvers(
    reviews: list[dict],
    head_sha: str,
    permission_of: Callable[[str], str],
    contributors: frozenset[str] = frozenset(),
) -> list[str]:
    approvers = []
    for login, r in sorted(latest_verdict_by_reviewer(reviews).items()):
        if r["state"] != "APPROVED" or r.get("commit_id") != head_sha:
            continue
        if r["user"].get("type") != "User" or login in contributors:
            continue
        if permission_of(login) in WRITE_PERMISSIONS:
            approvers.append(login)
    return approvers


def commit_contributors(commits: list[dict]) -> frozenset[str]:
    """Logins that authored or committed on the PR. A commit with no linked
    account can't be attributed, so nobody's approval counts for it."""
    logins = set()
    for c in commits:
        for role in ("author", "committer"):
            login = (c.get(role) or {}).get("login")
            if not login:
                raise ReviewLookupError(
                    f"commit {c.get('sha', '?')[:12]} has a {role} with no GitHub "
                    "account, so its approvals can't be checked for self-review; add "
                    "that email to the GitHub account, or amend the commit, then "
                    "re-run this job"
                )
            logins.add(login)
    return frozenset(logins)


def github_approvers() -> list[str]:
    token = os.environ["GH_TOKEN"]
    api = f"https://api.github.com/repos/{os.environ['REPO']}"
    pr = os.environ["PR_NUMBER"]
    head_sha = os.environ["HEAD_SHA"]
    reviews = _get_all(f"{api}/pulls/{pr}/reviews", token)
    commits = _get_all(f"{api}/pulls/{pr}/commits", token)
    if len(commits) >= MAX_PR_COMMITS:
        raise ReviewLookupError(
            f"GitHub lists at most {MAX_PR_COMMITS} of a PR's commits, so the "
            "authors of later ones can't be ruled out as approvers; squash the "
            "branch, then re-run this job"
        )
    contributors = commit_contributors(commits)

    def permission_of(login: str) -> str:
        try:
            body = _get(f"{api}/collaborators/{login}/permission", token)
        except urllib.error.HTTPError as exc:
            if exc.code == 404:
                return "none"
            raise
        role = body.get("role_name") or ""
        return role if role in WRITE_PERMISSIONS else body.get("permission", "none")

    return human_approvers(reviews, head_sha, permission_of, contributors)


def quote_path(path: str) -> str:
    """JSON-quoted with backticks escaped, so a name can't leave a code block."""
    return json.dumps(path).replace("`", "\\u0060")


def held_message(pr: str, head_sha: str, files: list[str], blocker: str = "") -> str:
    repo = os.environ.get("REPO", "<owner>/<repo>")
    listing = "\n".join(f"  {quote_path(f)}" for f in files[:MAX_LISTED_FILES])
    if len(files) > MAX_LISTED_FILES:
        listing += f"\n  and {len(files) - MAX_LISTED_FILES} more (see the job log)"
    if blocker:
        return (
            f"Regeneration PR #{pr} changes files outside the generated paths, and "
            f"its approvals can't be checked: {blocker}\n{listing}"
        )
    return (
        f"Regeneration PR #{pr} changes files outside the generated paths, so a "
        "human has to read it before it lands:\n"
        f"{listing}\n\n"
        "To land it:\n"
        f"  1. Someone with write access who has no commit on the PR approves its "
        f"current head ({head_sha[:12]}).\n"
        "  2. Once this CI run has finished, use \"Re-run failed jobs\" on it.\n"
        "  3. If autoland has withdrawn auto-merge (it does when the branch has a "
        "human commit), merge by hand with the subject Replay needs:\n"
        f"       gh pr merge {pr} --merge --subject \"[fern-replay] SDK regeneration "
        f"(#{pr})\" --repo {repo}\n"
        "Any push after the approval, including autoland merging main in, moves "
        "the head and needs a fresh approval."
    )


HELD = 3


def check(
    base: str, head: str, approvers: Callable[[], list[str]]
) -> tuple[int, list[str], str]:
    """0 pass, 1 fail, HELD waiting for a human; plus the paths that need one
    and, when the approvals can't be checked, why."""
    modes = changed_modes(base, head)
    print(f"Changed files ({len(modes)}) against {base[:12]}:")
    classes: dict[PathClass, list[str]] = {c: [] for c in PathClass}
    for path, (old_mode, new_mode) in modes.items():
        cls = classify(path, base, head)
        if cls == PathClass.AUTOLAND and not {old_mode, new_mode} <= PLAIN_MODES:
            cls = PathClass.REVIEW
        classes[cls].append(path)
        print(f"  {cls:9} {path}")

    if classes[PathClass.FORBIDDEN]:
        print("::error::A regeneration must not touch .github/ or .fernignore:")
        for path in classes[PathClass.FORBIDDEN]:
            print(f"  {path}")
        return 1, [], ""

    review = classes[PathClass.REVIEW]
    if not review:
        print("OK: every change is generator-owned; regeneration shape check passed.")
        return 0, [], ""

    pr = os.environ.get("PR_NUMBER", "?")
    head_sha = os.environ.get("HEAD_SHA", head)
    try:
        names = approvers()
    except ReviewLookupError as exc:
        # Something a human on the PR has to fix, so it is held and commented.
        print(f"::error::Could not check the PR's approvals, failing closed: {exc}")
        print(held_message(pr, head_sha, review, str(exc)))
        return HELD, review, str(exc)
    except (KeyError, OSError, ValueError, TypeError, http.client.HTTPException) as exc:
        print(f"::error::Could not check the PR's approvals, failing closed: {exc}")
        return 1, [], ""

    if names:
        print(f"OK: changes outside the generated paths approved at HEAD by {', '.join(names)}.")
        return 0, [], ""

    print("::error::This regeneration needs a human review; see the log for the files and steps.")
    print(held_message(pr, head_sha, review))
    return HELD, review, ""


def notify_held(pr: str, head_sha: str, text: str) -> None:
    """One comment per held head, so a red check on a bot PR gets noticed."""
    token = os.environ["GH_TOKEN"]
    api = f"https://api.github.com/repos/{os.environ['REPO']}/issues/{pr}/comments"
    marker = f"{HELD_MARKER}<!-- {head_sha} -->"
    try:
        if any(marker in (c.get("body") or "") for c in _get_all(api, token)):
            return
        _request(api, token, {"body": f"{marker}\n```\n{text}\n```"})
    except (OSError, ValueError, http.client.HTTPException) as exc:
        print(f"::warning::Could not comment on #{pr}: {exc}")


def select_prs(pulls: list[dict], head_sha: str, event_pr: str, event_ref: str) -> list[str]:
    prs = {
        str(p["number"])
        for p in pulls
        if p.get("state") == "open"
        and (p.get("head") or {}).get("sha") == head_sha
        and str((p.get("head") or {}).get("ref", "")).startswith("fern-bot/")
    }
    if event_pr and event_ref.startswith("fern-bot/"):
        prs.add(event_pr)
    return sorted(prs, key=int)


def ci(main_ref: str = "origin/main") -> int:
    """Branch protection reads a required check per commit, so every run at a
    regeneration's head SHA, whatever its event or branch, checks each open
    fern-bot/ PR headed there instead of reporting green unchecked."""
    token = os.environ["GH_TOKEN"]
    repo = os.environ["REPO"]
    event_pr = os.environ.get("EVENT_PR", "")
    event_ref = os.environ.get("EVENT_REF", "")
    head_sha = git("rev-parse", "HEAD").strip()
    try:
        pulls = _get_all(f"https://api.github.com/repos/{repo}/commits/{head_sha}/pulls", token)
    except (OSError, ValueError, http.client.HTTPException) as exc:
        print(f"::error::Could not list the PRs at {head_sha}, failing closed: {exc}")
        return 1
    prs = select_prs(pulls, head_sha, event_pr, event_ref)
    if not prs:
        if event_ref.startswith("fern-bot/"):
            print(f"::error::No open PR has {event_ref} at {head_sha} as its head; failing closed.")
            return 1
        print(f"No open fern-bot/ PR is headed at {head_sha}; shape check skipped.")
        return 0

    # With several merge bases `git merge-base` prints one; check against all.
    bases = git("merge-base", "--all", main_ref, "HEAD").split()
    rc = 0
    for pr in prs:
        print(f"::group::Regeneration PR #{pr}")
        os.environ.update(PR_NUMBER=pr, HEAD_SHA=head_sha)
        cached: list[list[str]] = []

        def approvers() -> list[str]:
            if not cached:
                cached.append(github_approvers())
            return cached[0]

        results = [check(base, "HEAD", approvers) for base in bases]
        print("::endgroup::")
        codes = {code for code, _, _ in results}
        if codes != {0}:
            rc = 1
        if HELD in codes and 1 not in codes:
            held = sorted({p for _, paths, _ in results for p in paths})
            blocker = next((b for _, _, b in results if b), "")
            notify_held(pr, head_sha, held_message(pr, head_sha, held, blocker))
    return rc


def main(argv: list[str]) -> int:
    if argv[1:] == ["ci"]:
        return ci()
    if len(argv) != 3:
        print(__doc__.split("Usage:")[1].strip(), file=sys.stderr)
        return 2
    return 1 if check(argv[1], argv[2], github_approvers)[0] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
