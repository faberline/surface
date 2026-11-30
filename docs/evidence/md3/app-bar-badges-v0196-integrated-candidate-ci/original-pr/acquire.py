#!/usr/bin/env python3
"""Retain or verify an exact first GitHub attempt for q96 App bar badges #283."""

import argparse
from datetime import datetime
from pathlib import Path, PurePosixPath
import json
import re
import shutil
import subprocess

from read_q96_browser_zip import check_pins, digest, read_artifact, require

REPO = "faberline/surface"
GH = "/opt/homebrew/bin/gh"
HEAD = "d2227a786c471c9e20680fa98f543eac796e3d71"
ORIGINAL_HEAD = "0ce054cce43a25372fe8e074d03cd6263ae9c289"
BASE = "596c1c4a691442bcf68aa878a2ed8cf8b4bd460f"
TREE = "f76553f5235ea3a4c035844d5752e1060ee95f52"
BRANCH = "codex/md3-app-bar-badges-v0196"
SOURCE_SHA = "ed5dd92e124ef52a5213d880c43e4ad6d9bc5b17df272e878bd9021ebc56fbad"
WORKFLOW = ".github/workflows/ci.yml"
TOOLS = ("acquire.py", "read_q96_browser_zip.py", "verify_badge_label.py", "verify_tab_system_colors.py", "verify_hero_carousel.py", "verify_icon_only_tabs.py", "verify_app_bar_badges.py", "evidence_common.py")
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
    require(
        (c["base"], c["source_tree"], c["source_files"], c["source_manifest_sha256"], c["pr_number"], c["original_head"])
        == (BASE, TREE, 735, SOURCE_SHA, 283, ORIGINAL_HEAD),
        "q96 source, base, or PR pin differs",
    )
    require((c["branch"] == BRANCH and c["head"] == HEAD)
            or (c["branch"] == "main" and c["event"] == "push" and c["head"] != HEAD),
            "q96 exact branch or checkout mode differs")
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
    require(len(names) == 735 and names == sorted(set(names)), "source manifest inventory differs")


def exact_jobs(c, metadata):
    run = metadata["run"]
    candidate = metadata["candidate"]
    checkout = metadata["checkout"]
    pr = metadata["pull"]
    require(
        pr["number"] == c["pr_number"]
        and pr["head"]["sha"] == HEAD and pr["head"]["ref"] == BRANCH
        and pr["base"]["sha"] == BASE and pr["base"]["ref"] == "main"
        and pr["head"]["repo"]["full_name"] == pr["base"]["repo"]["full_name"] == REPO
        and (pr.get("body") or "").splitlines()[:1] == ["Refs #29"],
        "PR snapshot does not bind q96 and App bar Badge issue 29",
    )
    if c["branch"] == "main":
        require(pr["state"] == "closed" and pr["merged"] is True
                and pr["merge_commit_sha"] == c["checkout"], "main does not point to the exact PR squash")
    else:
        require(pr["state"] == "open", "candidate PR is no longer open")
    require(candidate["sha"] == HEAD and candidate["tree"]["sha"] == TREE
            and [row["sha"] for row in candidate["parents"]] == [ORIGINAL_HEAD, BASE],
            "q96 candidate commit differs")
    parents = ([BASE, HEAD] if c["event"] == "pull_request" else
               [BASE] if c["branch"] == "main" else [ORIGINAL_HEAD, BASE])
    require(checkout["sha"] == c["checkout"] and checkout["tree"]["sha"] == TREE
            and [row["sha"] for row in checkout["parents"]] == parents,
            "first attempt used a different checkout")
    require(
        (run["id"], run["run_attempt"], run["head_sha"], run["event"], run["head_branch"], run["path"], run["status"])
        == (c["run_id"], 1, c["head"], c["event"], c["branch"], WORKFLOW, "completed")
        and run["head_repository"]["full_name"] == run["repository"]["full_name"] == REPO,
        "original first attempt identity or terminal state differs",
    )
    linked = [(row["number"], row["head"]["sha"], row["base"]["sha"]) for row in run["pull_requests"]]
    if c["branch"] == "main":
        require(not linked or linked == [(c["pr_number"], HEAD, BASE)], "main workflow PR linkage differs")
    else:
        require(linked == [(c["pr_number"], HEAD, BASE)], "workflow PR linkage differs")
    rows = metadata["jobs"]["jobs"]
    jobs = {job["name"]: job for job in rows}
    require(len(rows) == 2 and set(jobs) == set(REQUIRED_STEPS), "first attempt job inventory differs")
    for name, job_id in ((BUILD_JOB, c["build_job_id"]), (BROWSER_JOB, c["browser_job_id"])):
        job = jobs[name]
        require((job["id"], job["run_id"], job["run_attempt"], job["head_sha"], job["status"])
                == (job_id, c["run_id"], 1, c["head"], "completed"), "first attempt job identity differs")
        if run["conclusion"] == "success":
            steps = {step["name"]: step for step in job["steps"]}
            require(job["conclusion"] == "success" and all(
                steps[name]["status"] == "completed" and steps[name]["conclusion"] == "success"
                for name in REQUIRED_STEPS[name]), "a required hosted step failed")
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
