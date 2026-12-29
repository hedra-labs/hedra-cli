#!/usr/bin/env python3
"""Decide whether a fern-bot/ regeneration PR may land without a human.

Called by the required `regen-shape` job in ci.yml. autoland-regen.yml approves
and auto-merges every fern-api[bot] regeneration, so this job is the only thing
standing between a regeneration and main. It used to refuse only .github/ and
.fernignore, which let a regeneration change any dependency, add a build
script, or rewrite the hand-patched runtime that holds API keys and TLS
(src/http.rs, src/auth/) with nobody reading it.

It is an allowlist now. Every changed path falls in one of three classes:

  forbidden    .github/ and .fernignore. Always fails; a regeneration has no
               business there, and a PR touching ci.yml could rewrite this very
               check. autoland-regen.yml repeats the refusal from main.
  autoland     The generated API surface (GENERATED below), plus the three
               crate manifests and Cargo.lock when the only change is a version
               stamp or the description's spec version.
  review       Everything else: the vendored runtime under src/, hand-written
               CLI files, a build.rs, any other manifest or lockfile change.
               Passes only once a human with write access has approved the
               PR's current head commit. autoland's own approval is a bot's and
               does not count, so the PR waits for a person, who approves and
               then re-runs this job.

The src/ runtime is not generated-only: a generator bump rewrites it (last in
bc3b886) and refresh-lockfile.yml re-patches src/http.rs. That is exactly why
it lands through review rather than the allowlist.

Usage:
  regen-shape.py <base> <head>

Environment (the review lookup; needed only when a path is in `review`):
  GH_TOKEN, REPO (owner/name), PR_NUMBER, HEAD_SHA
"""

from __future__ import annotations

import fnmatch
import json
import os
import subprocess
import sys
import tomllib
import urllib.error
import urllib.request

FORBIDDEN = (".github/*", ".fernignore")

# Paths only the generator writes. Derived from every `[fern-generated] Update
# SDK` commit and every regeneration merge on main. Anything the generator also
# emits but a human owns (README.md, LICENSE, the vendored runtime) stays off.
GENERATED = (
    "hedra-cli-sdk/src/*",
    "hedra-cli-types/src/*",
    "cli/hedra-cli/main.rs",
    "cli/hedra-cli/sdk.rs",
    "cli/hedra-cli/openapi0.json",
    "reference.md",
    ".agents/skills/custom-commands/SKILL.md",
    ".fern/replay.lock",
)

MANIFESTS = ("Cargo.toml", "hedra-cli-sdk/Cargo.toml", "hedra-cli-types/Cargo.toml")
LOCKFILE = "Cargo.lock"

WRITE_PERMISSIONS = {"admin", "maintain", "write"}


def matches(path: str, patterns: tuple[str, ...]) -> bool:
    # fnmatch's `*` crosses `/`, so "dir/*" covers the whole subtree.
    return any(fnmatch.fnmatchcase(path, p) for p in patterns)


def git(*args: str) -> str:
    return subprocess.run(
        ["git", *args], check=True, stdout=subprocess.PIPE, text=True
    ).stdout


def show(rev: str, path: str) -> str | None:
    proc = subprocess.run(
        ["git", "show", f"{rev}:{path}"],
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        text=True,
    )
    return proc.stdout if proc.returncode == 0 else None


def _drop_path_dep_versions(node):
    # `{ path = "...", version = "..." }` dependencies on workspace members are
    # restamped together with the members' own versions.
    if isinstance(node, dict):
        out = {k: _drop_path_dep_versions(v) for k, v in node.items()}
        if "path" in out:
            out.pop("version", None)
        return out
    if isinstance(node, list):
        return [_drop_path_dep_versions(v) for v in node]
    return node


def normalize_manifest(text: str) -> dict:
    doc = tomllib.loads(text)
    package = doc.get("package")
    if isinstance(package, dict):
        package.pop("version", None)
        package.pop("description", None)
    return _drop_path_dep_versions(doc)


def normalize_lock(text: str) -> list:
    doc = tomllib.loads(text)
    packages = doc.get("package", [])
    members = {p["name"] for p in packages if "source" not in p}
    out = []
    for p in packages:
        p = dict(p)
        if p["name"] in members and "source" not in p:
            p.pop("version", None)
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


def classify(path: str, base: str, head: str) -> str:
    if matches(path, FORBIDDEN):
        return "forbidden"
    if matches(path, GENERATED):
        return "autoland"
    if path in MANIFESTS or path == LOCKFILE:
        if only_version_stamps(path, show(base, path), show(head, path)):
            return "autoland"
    return "review"


def _get(url: str, token: str):
    req = urllib.request.Request(
        url,
        headers={
            "Authorization": f"Bearer {token}",
            "Accept": "application/vnd.github+json",
            "X-GitHub-Api-Version": "2022-11-28",
        },
    )
    with urllib.request.urlopen(req, timeout=30) as resp:
        return json.load(resp)


def latest_reviews(reviews: list) -> dict:
    # A reviewer's latest approve / request-changes / dismissal is their verdict;
    # plain comments do not change it.
    latest: dict = {}
    for r in sorted(reviews, key=lambda r: r.get("submitted_at") or ""):
        if r.get("state") in ("APPROVED", "CHANGES_REQUESTED", "DISMISSED"):
            latest[r["user"]["login"]] = r
    return latest


def human_approvers(reviews: list, head_sha: str, permission_of) -> list[str]:
    approvers = []
    for login, r in sorted(latest_reviews(reviews).items()):
        if r["state"] != "APPROVED" or r.get("commit_id") != head_sha:
            continue
        if r["user"].get("type") != "User":
            continue
        if permission_of(login) in WRITE_PERMISSIONS:
            approvers.append(login)
    return approvers


def github_approvers() -> list[str]:
    token = os.environ["GH_TOKEN"]
    repo = os.environ["REPO"]
    pr = os.environ["PR_NUMBER"]
    head_sha = os.environ["HEAD_SHA"]
    api = f"https://api.github.com/repos/{repo}"
    reviews: list = []
    page = 1
    while True:
        batch = _get(f"{api}/pulls/{pr}/reviews?per_page=100&page={page}", token)
        reviews.extend(batch)
        if len(batch) < 100:
            break
        page += 1

    def permission_of(login: str) -> str:
        body = _get(f"{api}/collaborators/{login}/permission", token)
        role = body.get("role_name") or ""
        return role if role in WRITE_PERMISSIONS else body.get("permission", "none")

    return human_approvers(reviews, head_sha, permission_of)


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print(__doc__.split("Usage:")[1].strip(), file=sys.stderr)
        return 2
    base, head = argv[1], argv[2]
    changed = [p for p in git("diff", "--name-only", "--no-renames", base, head).splitlines() if p]
    print(f"Changed files ({len(changed)}):")
    classes: dict[str, list[str]] = {"forbidden": [], "autoland": [], "review": []}
    for path in changed:
        cls = classify(path, base, head)
        classes[cls].append(path)
        print(f"  {cls:9} {path}")

    if classes["forbidden"]:
        for path in classes["forbidden"]:
            print(f"::error::A regeneration must not touch .github/ or .fernignore ({path}).")
        return 1

    if not classes["review"]:
        print("OK: every change is generator-owned; regeneration shape check passed.")
        return 0

    try:
        approvers = github_approvers()
    except (KeyError, urllib.error.URLError, ValueError) as exc:
        print(f"::error::Could not read the PR's reviews ({exc}); failing closed.")
        approvers = []

    if approvers:
        print(f"OK: changes outside the generated paths approved at HEAD by {', '.join(approvers)}.")
        return 0

    print(
        "::error::This regeneration changes files outside the generated paths, so it "
        "needs a human: someone with write access must review and approve the current "
        "head commit, then re-run this job. Files:"
    )
    for path in classes["review"]:
        print(f"::error::  {path}")
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
