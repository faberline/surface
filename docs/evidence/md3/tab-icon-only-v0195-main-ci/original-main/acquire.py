#!/usr/bin/env python3
"""Retain or verify the exact first GitHub main attempt after q95 PR #279."""

import argparse
from datetime import datetime
from pathlib import Path, PurePosixPath
import json
import re
import shutil
import subprocess

from read_q95_browser_zip import check_pins, digest, read_artifact, require

REPO = "faberline/surface"
GH = "/opt/homebrew/bin/gh"
HEAD = "54ba3014c7d43030665f4b5f11ccc0e9a225bf96"
MAIN_HEAD = "6e42f8829054d94091b6804b8d8ec6e759fadb3b"
MAIN_TREE = "9b44b1ed97aa623fe506f51a8ce315d109b4e287"
MAIN_PARENT = "967fc56c909ffa182b047fd13a1627a3234f129d"
BASE = "226323bf4423a2995cd18c113b8d6a9d0200c082"
TREE = "0e147d08a8524d49f88f89df0582ad1bb283a46b"
BRANCH = "main"
SOURCE_SHA = "0beb46aa57a2cbcda46da74ea31e3207dd1aa422390142b3f3e909ba7e5ed330"
WORKFLOW = ".github/workflows/ci.yml"
TOOLS = ("acquire.py", "read_q95_browser_zip.py", "verify_badge_label.py", "verify_tab_system_colors.py", "verify_hero_carousel.py", "verify_icon_only_tabs.py", "evidence_common.py")
BUILD_JOB = "build-and-behavior"
BROWSER_JOB = "browser-e2e"
BROWSER_ARTIFACT = "surface-e2e-artifacts"
REQUIRED_STEPS = {
    BUILD_JOB: (
        "Run actions/checkout@v4",
        "Run cargo xtask provenance",
        "Run cargo fmt --all --check",
        "Run cargo clippy --locked --workspace --all-targets --all-features -- -D warnings",
        "Run cargo test --locked --workspace --all-features",
        "Run cargo check --locked --target wasm32-unknown-unknown -p surface-showcase -p surface-material-gallery --all-features --lib",
        "Run cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --all-features --lib --test consumer_contract",
        "Run cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --no-default-features --lib --test consumer_contract",
    ),
    BROWSER_JOB: ("Run actions/checkout@v4", "Run surface-e2e", "Run actions/upload-artifact@v4"),
}


def data(path):
    return json.loads(path.read_text())


def write(path, value):
    with path.open("x") as stream:
        json.dump(value, stream, indent=2, sort_keys=True, ensure_ascii=False)
        stream.write("\n")


def gh_command(endpoint):
    return [GH, "api", "--method", "GET", f"repos/{REPO}/{endpoint}"]


def gh(endpoint):
    return json.loads(subprocess.check_output(gh_command(endpoint)))


def timestamp(value):
    return datetime.fromisoformat(value.replace("Z", "+00:00"))


def exact_config(path):
    c = check_pins(path)
    require((c["head"], c["checkout"], c["source_tree"], c["source_files"],
             c["source_manifest_sha256"], c["pr_number"], c["branch"], c["event"])
            == (MAIN_HEAD, MAIN_HEAD, MAIN_TREE, 730, SOURCE_SHA, 279, "main", "push"),
            "q95 actual-main source or CI pin differs")
    return c


def source_inventory(path):
    require(digest(path) == SOURCE_SHA, "source manifest digest differs")
    rows = path.read_text().splitlines()
    names = []
    for row in rows:
        match = re.fullmatch(r"[0-9a-f]{64}  (.+)", row)
        require(match, "source manifest row is malformed")
        name = match[1]
        rel = PurePosixPath(name)
        require(rel.as_posix() == name and not rel.is_absolute() and ".." not in rel.parts, "unsafe source path")
        names.append(name)
    require(len(names) == 730 and names == sorted(set(names)), "source manifest inventory differs")


def exact_jobs(c, metadata):
    run, candidate, checkout, pr = (metadata[k] for k in ("run", "candidate", "checkout", "pull"))
    require(pr["number"] == 279 and pr["state"] == "closed" and pr["merged"] is True
            and pr["merge_commit_sha"] == MAIN_HEAD
            and pr["head"]["sha"] == HEAD and pr["head"]["ref"] == "codex/md3-tab-icon-only-v0195"
            and pr["base"]["sha"] == BASE and pr["base"]["ref"] == "main"
            and pr["head"]["repo"]["full_name"] == pr["base"]["repo"]["full_name"] == REPO
            and (pr.get("body") or "").splitlines()[:1] == ["Refs #44"],
            "closed PR snapshot does not bind q95 candidate and Tabs issue 44")
    require(candidate["sha"] == HEAD and candidate["tree"]["sha"] == TREE
            and [row["sha"] for row in candidate["parents"]] == [BASE],
            "original q95 candidate commit differs")
    require(checkout["sha"] == MAIN_HEAD and checkout["tree"]["sha"] == MAIN_TREE
            and [row["sha"] for row in checkout["parents"]] == [MAIN_PARENT]
            and c["checkout"] == MAIN_HEAD,
            "actual main squash tree or sole predecessor differs")
    require((run["id"], run["run_attempt"], run["head_sha"], run["event"], run["head_branch"], run["path"], run["status"])
            == (c["run_id"], 1, MAIN_HEAD, "push", "main", WORKFLOW, "completed")
            and run["head_repository"]["full_name"] == run["repository"]["full_name"] == REPO,
            "first exact main attempt identity or terminal state differs")
    rows = metadata["jobs"]["jobs"]
    jobs = {job["name"]: job for job in rows}
    require(len(rows) == 2 and set(jobs) == set(REQUIRED_STEPS), "first main attempt job inventory differs")
    for name, job_id in ((BUILD_JOB, c["build_job_id"]), (BROWSER_JOB, c["browser_job_id"])):
        job = jobs[name]
        require((job["id"], job["run_id"], job["run_attempt"], job["head_sha"], job["status"])
                == (job_id, c["run_id"], 1, MAIN_HEAD, "completed"), "main first-attempt job lineage differs")
        if run["conclusion"] == "success":
            steps = {step["name"]: step for step in job["steps"]}
            require(job["conclusion"] == "success" and all(
                steps[step_name]["status"] == "completed" and steps[step_name]["conclusion"] == "success"
                for step_name in REQUIRED_STEPS[name]), "a required hosted step failed")
    return jobs


def first_artifact(c, job, listing):
    require(listing["total_count"] == len(listing["artifacts"]) <= 100, "artifact listing is incomplete")
    start, end = job["started_at"], job["completed_at"]
    if start is None or end is None:
        return None
    matches = [a for a in listing["artifacts"] if a["name"] == BROWSER_ARTIFACT
               and timestamp(start) <= timestamp(a["created_at"]) <= timestamp(end)]
    require(len(matches) <= 1, "the Browser job has ambiguous original artifacts")
    if not matches:
        return None
    artifact = matches[0]
    require(artifact["workflow_run"]["id"] == c["run_id"]
            and artifact["workflow_run"]["head_sha"] == c["head"]
            and re.fullmatch(r"sha256:[0-9a-f]{64}", artifact["digest"] or "")
            and artifact["size_in_bytes"] > 0 and not artifact["expired"],
            "original artifact does not bind this first attempt")
    return artifact


def raw_download(endpoint, path):
    with path.open("xb") as stream:
        result = subprocess.run(gh_command(endpoint), stdout=stream, stderr=subprocess.DEVNULL, check=False)
    return result.returncode == 0


def inspect(folder):
    c = exact_config(folder / "config.json")
    source_inventory(folder / "source.sha256")
    metadata = data(folder / "metadata.json")
    jobs = exact_jobs(c, metadata)
    outcome = metadata["run"]["conclusion"]
    archive = folder / "original-artifact.zip"
    artifact = first_artifact(c, jobs[BROWSER_JOB], metadata["artifact_listing"])
    if archive.is_file():
        require(artifact and archive.stat().st_size == artifact["size_in_bytes"]
                and digest(archive) == artifact["digest"][7:], "original ZIP digest or size differs")
    downloads = data(folder / "downloads.json")
    if outcome != "success":
        return {"acceptance": False, "outcome": outcome, "run": c["run_id"], "downloads": downloads}
    require(artifact and archive.is_file() and all(downloads.values()), "passing attempt evidence is incomplete")
    build = (folder / "build.log").read_text(errors="replace")
    checkouts = re.findall(r"git log -1 --format=%H\r?\n\S+ ([0-9a-f]{40})", build)
    tests = re.findall(r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", build)
    require(checkouts == [c["checkout"]] and "provenance:" in build
            and tests and all(status == "ok" and failed == "0" for status, _, failed, _ in tests),
            "checkout, provenance, or Rust test log differs")
    evidence = read_artifact(archive, folder / "browser.log", folder / "config.json",
                             artifact["digest"], artifact["size_in_bytes"])
    return {"acceptance": True, "outcome": outcome, "run": c["run_id"],
            "rust_tests": sum(int(passed) for _, passed, _, _ in tests),
            "artifact_id": artifact["id"], "browser": evidence}


def collect(config, source, out):
    c = exact_config(config)
    source_inventory(source)
    require(out.is_relative_to(Path("/tmp").resolve()), "use a fresh output directory under /tmp")
    out.mkdir(mode=0o700)
    metadata = {
        "pull": gh(f"pulls/{c['pr_number']}"),
        "candidate": gh(f"git/commits/{HEAD}"),
        "checkout": gh(f"git/commits/{c['checkout']}"),
        "run": gh(f"actions/runs/{c['run_id']}/attempts/1"),
        "jobs": gh(f"actions/runs/{c['run_id']}/attempts/1/jobs?per_page=100"),
        "artifact_listing": gh(f"actions/runs/{c['run_id']}/artifacts?per_page=100"),
    }
    write(out / "metadata.json", metadata)
    jobs = exact_jobs(c, metadata)
    artifact = first_artifact(c, jobs[BROWSER_JOB], metadata["artifact_listing"])
    shutil.copy2(config, out / "config.json")
    shutil.copy2(source, out / "source.sha256")
    for name in TOOLS:
        shutil.copy2(Path(__file__).resolve().parent / name, out / name)
    completed = {}
    for name, endpoint in (
        ("build.log", f"actions/jobs/{c['build_job_id']}/logs"),
        ("browser.log", f"actions/jobs/{c['browser_job_id']}/logs"),
    ):
        completed[name] = raw_download(endpoint, out / name)
    if artifact:
        partial = out / "original-artifact.download"
        completed["original-artifact.zip"] = raw_download(f"actions/artifacts/{artifact['id']}/zip", partial)
        if completed["original-artifact.zip"]:
            partial.rename(out / "original-artifact.zip")
    write(out / "downloads.json", completed)
    result = inspect(out)
    write(out / "verified.json", result)
    (out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.name}\n" for path in sorted(out.iterdir()) if path.is_file()
    ))
    return result


def verify(folder, seal):
    manifest = folder / "SHA256SUMS"
    require(digest(manifest) == seal, "sealed package digest differs")
    rows = [line.split("  ", 1) for line in manifest.read_text().splitlines()]
    paths = [path.name for path in sorted(folder.iterdir()) if path != manifest]
    require([name for _, name in rows] == paths, "sealed package file set differs")
    for checksum, name in rows:
        path = folder / name
        require(path.is_file() and not path.is_symlink() and digest(path) == checksum,
                "sealed package content differs")
    fresh = inspect(folder)
    require(json.loads(json.dumps(fresh)) == data(folder / "verified.json"), "offline result differs")
    return fresh


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="mode", required=True)
    acquisition = modes.add_parser("collect")
    acquisition.add_argument("--config", type=Path, required=True)
    acquisition.add_argument("--source-manifest", type=Path, required=True)
    acquisition.add_argument("--out", type=Path, required=True)
    readback = modes.add_parser("verify")
    readback.add_argument("package", type=Path)
    readback.add_argument("--seal", required=True)
    args = parser.parse_args()
    if args.mode == "collect":
        result = collect(args.config.resolve(strict=True), args.source_manifest.resolve(strict=True),
                         args.out.resolve())
    else:
        result = verify(args.package.resolve(strict=True), args.seal)
    print(json.dumps(result, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
