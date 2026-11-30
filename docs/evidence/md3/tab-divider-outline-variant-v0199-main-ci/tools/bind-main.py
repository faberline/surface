#!/usr/bin/env python3
"""Bind the earliest first post-squash main CI attempt for q99 PR #286.

All GitHub calls are GET requests. This script writes only to a new output
folder under /tmp after the exact squash and first attempt are identified.
"""
import json
import re
import subprocess
from pathlib import Path
from urllib.parse import urlencode

GH = "/opt/homebrew/bin/gh"
REPO = "faberline/surface"
PR = 286
ISSUE = 44
BRANCH = "codex/md3-tab-divider-outline-variant-v0199"
HEAD = "16735db64b0ba795cfdb6b87ca8858c2d97bb6a6"
TESTED = "34d1ec5a52758909a853e537f8a0ee2711979e3b"
TREE = "1a8a98cf750458d85a63a70fab175d9269816d75"
BASE = "15f53bb689386eb4eba4a23007c0a9a41cb6fea6"
SOURCE_FILES = 735
SOURCE_SHA = "3bacb4e6aaf538ed80f2c9c71aefe45d3faa0dab620a3adfce00bc13aa5b3051"
WORKFLOW = ".github/workflows/ci.yml"

def need(ok, message):
    if not ok:
        raise SystemExit(message)

def gh(path):
    return json.loads(subprocess.check_output(
        [GH, "api", "--method", "GET", f"repos/{REPO}/{path}"]))

def parents(commit):
    return [row["sha"] for row in commit["parents"]]

def main():
    import argparse
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--manifest", type=Path,
                    default=Path("/tmp/surface-md3-recovery/q99-r2-hosted-tools/source.sha256"))
    ap.add_argument("--squash", required=True, help="exact squash SHA provided after merge")
    ap.add_argument("--run-id", type=int, required=True,
                    help="exact earliest main run ID provided after merge")
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()
    need(re.fullmatch(r"[0-9a-f]{40}", args.squash) and args.run_id > 0,
         "Supply the exact 40-character squash SHA and positive main run ID.")
    out = args.out.resolve()
    need(out.is_relative_to(Path("/tmp").resolve()) and not out.exists(),
         "Use a fresh output path under /tmp.")
    manifest = args.manifest.resolve(strict=True)
    import hashlib
    rows = manifest.read_text().splitlines()
    need(len(rows) == SOURCE_FILES and hashlib.sha256(manifest.read_bytes()).hexdigest() == SOURCE_SHA,
         "The submitted source manifest differs from the pinned q99 source.")
    need(all(re.fullmatch(r"[0-9a-f]{64}  [^/].*", row) for row in rows),
         "Source manifest rows are malformed.")

    pr = gh(f"pulls/{PR}")
    need((pr["number"], pr["state"], pr["merged"], pr["head"]["sha"],
          pr["head"]["ref"], pr["base"]["sha"], pr["base"]["ref"],
          pr["head"]["repo"]["full_name"], pr["base"]["repo"]["full_name"])
         == (PR, "closed", True, HEAD, BRANCH, BASE, "main", REPO, REPO),
         "PR #286 is not the expected merged q99 candidate.")
    need((pr.get("body") or "").splitlines()[:1] == [f"Refs #{ISSUE}"],
         "PR body does not start with the expected issue reference.")
    candidate = gh(f"git/commits/{HEAD}")
    need(candidate["tree"]["sha"] == TREE and parents(candidate) == [TESTED],
         "Candidate tree or sole parent differs from the q99 source pins.")
    squash = pr["merge_commit_sha"]
    need(squash == args.squash, "Supplied squash SHA differs from the merged PR.")
    commit = gh(f"git/commits/{squash}")
    need(commit["sha"] == squash and commit["tree"]["sha"] == TREE and parents(commit) == [BASE],
         "The PR squash tree or sole parent differs from the pinned q99 source.")
    query = urlencode({"branch": "main", "event": "push", "head_sha": squash, "per_page": 100})
    inventory = gh(f"actions/workflows/ci.yml/runs?{query}")
    rows = inventory["workflow_runs"]
    need(inventory["total_count"] == len(rows) <= 100,
         "The first-main run inventory is incomplete; page it before binding.")
    matches = [r for r in rows if
               (r["head_sha"], r["head_branch"], r["event"], r["path"])
               == (squash, "main", "push", WORKFLOW)]
    matches.sort(key=lambda r: (r["run_number"], r["created_at"], r["id"]))
    need(matches, "No post-squash main CI run exists yet.")
    first = matches[0]
    need(first["id"] == args.run_id, "Supplied main run is not the earliest exact run.")
    run = gh(f"actions/runs/{first['id']}/attempts/1")
    jobs_response = gh(f"actions/runs/{first['id']}/attempts/1/jobs?per_page=100")
    jobs = {job["name"]: job for job in jobs_response["jobs"]}
    need(jobs_response["total_count"] == len(jobs_response["jobs"]) == 2
         and set(jobs) == {"build-and-behavior", "browser-e2e"},
         "First-main attempt job inventory differs.")
    need((run["id"], run["run_attempt"], run["head_sha"], run["head_branch"],
          run["event"], run["path"])
         == (first["id"], 1, squash, "main", "push", WORKFLOW),
         "First-main attempt identity differs.")
    linked = [(row["number"], row["head"]["sha"], row["base"]["sha"])
              for row in run.get("pull_requests", [])]
    need(not linked or linked == [(PR, HEAD, BASE)],
         "First-main attempt links to a different pull request.")
    need(all((j["run_id"], j["run_attempt"], j["head_sha"])
             == (first["id"], 1, squash) for j in jobs.values()),
         "A job does not belong to the first exact main attempt.")
    out.mkdir(mode=0o700)
    config = {
        "repo": REPO, "pr": PR, "issue": ISSUE, "branch": "main",
        "event": "push", "run_id": first["id"], "attempt": 1,
        "build_job_id": jobs["build-and-behavior"]["id"],
        "browser_job_id": jobs["browser-e2e"]["id"],
        "head": squash, "base": BASE, "candidate_head": HEAD,
        "candidate_tree": TREE, "checkout": squash, "checkout_tree": TREE,
        "source_files": SOURCE_FILES, "source_manifest_sha256": SOURCE_SHA,
        "workflow": WORKFLOW,
    }
    (out / "config.json").write_text(json.dumps(config, indent=2, sort_keys=True) + "\n")
    (out / "source.sha256").write_bytes(manifest.read_bytes())
    (out / "original-run-inventory.json").write_text(
        json.dumps(inventory, indent=2, sort_keys=True) + "\n")
    (out / "live-readback.json").write_text(json.dumps(
        {"pull": pr, "candidate": candidate,
         "squash": commit, "run": run, "jobs": jobs_response},
        indent=2, sort_keys=True) + "\n")
    print(json.dumps({"run_id": first["id"], "attempt": 1,
                      "status": run["status"], "conclusion": run["conclusion"],
                      "checkout": squash, "tree": TREE,
                      "jobs": {k: {"id": v["id"], "status": v["status"],
                                   "conclusion": v["conclusion"]} for k, v in jobs.items()}},
                     sort_keys=True))

if __name__ == "__main__":
    main()
