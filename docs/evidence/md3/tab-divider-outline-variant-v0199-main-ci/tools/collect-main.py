#!/usr/bin/env python3
"""Collect and verify the exact first post-squash q99 main CI attempt."""
import hashlib
import json
import re
import shutil
import stat
import subprocess
from datetime import datetime
from pathlib import Path, PurePosixPath
from zipfile import BadZipFile, ZipFile

from bind_constants import *  # noqa: F403

HERE = Path(__file__).resolve().parent
BUILD_JOB, BROWSER_JOB = "build-and-behavior", "browser-e2e"
SUITES = ("smoke", "ime", "material", "bridge-native", "bridge-native-compact",
          "bridge-web", "devtools-native", "devtools-headless")
MATERIAL = [n for n in range(1, 422) if n != 23]
IME = list(range(1, 21))
REQUIRED_BUILD = (
    "Run actions/checkout@v4", "Run cargo xtask provenance", "Run cargo fmt --all --check",
    "Run cargo clippy --locked --workspace --all-targets --all-features -- -D warnings",
    "Run cargo test --locked --workspace --all-features",
    "Run cargo check --locked --target wasm32-unknown-unknown -p surface-showcase -p surface-material-gallery --all-features --lib",
    "Run cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --all-features --lib --test consumer_contract",
    "Run cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --no-default-features --lib --test consumer_contract",
)
REQUIRED_BROWSER = ("Run actions/checkout@v4", "Run surface-e2e", "Run actions/upload-artifact@v4")
MEMBERS = {
    "browser-material.json", "browser-material-tab-label-fitting.json",
    "browser-material-tab-icon-only.json", "browser-material-app-bar-badges.json",
    "material-tabs-fitting-wide-light-200.png", "material-tabs-fitting-compact-dark-rtl-200.png",
    "material-tabs-icon-only-fixed-light.png", "material-tabs-icon-only-scroll-dark-rtl-200.png",
    *(f"material-app-bar-badges-{profile}-{state}.png"
      for profile in ("light", "dark-rtl-200") for state in ("pending", "dot", "cleared")),
    "material-tabs-divider.json", "material-tabs-divider-light.png", "material-tabs-divider-dark.png",
    "material-snackbar-keyboard-feedback.json",
    "material-snackbar-shortcut-action.png",
    "material-snackbar-inline-before.png",
    "material-snackbar-inline-after.png",
}

def need(condition, message):
    if not condition:
        raise ValueError(message)

def digest(path):
    h = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()

def gh(path):
    return json.loads(subprocess.check_output([GH, "api", "--method", "GET", f"repos/{REPO}/{path}"]))

def download(path, output):
    with Path(output).open("xb") as stream:
        subprocess.run([GH, "api", "--method", "GET", f"repos/{REPO}/{path}"],
                       stdout=stream, stderr=subprocess.PIPE, check=True)

def verify_manifest(path, config):
    rows = Path(path).read_text().splitlines()
    need(len(rows) == SOURCE_FILES and digest(path) == SOURCE_SHA
         and digest(path) == config["source_manifest_sha256"], "source manifest pin differs")
    names = []
    for row in rows:
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", row)
        need(match is not None, "malformed source manifest")
        p = PurePosixPath(match[2])
        need(p.as_posix() == match[2] and not p.is_absolute() and ".." not in p.parts,
             "unsafe path in source manifest")
        names.append(p.as_posix())
    need(names == sorted(set(names)), "manifest paths are not unique and sorted")

def verify_metadata(config, meta):
    pr, candidate, checkout, run, job_list, listing = (meta[k] for k in
        ("pull", "candidate", "checkout", "run", "jobs", "artifact_listing"))
    need((pr["number"], pr["state"], pr["merged"], pr["merge_commit_sha"],
          pr["head"]["sha"], pr["head"]["ref"], pr["base"]["sha"], pr["base"]["ref"])
         == (PR, "closed", True, config["head"], HEAD, BRANCH, BASE, "main"),
         "merged q99 PR or squash pins differ")
    need(pr["head"]["repo"]["full_name"] == pr["base"]["repo"]["full_name"] == REPO
         and (pr.get("body") or "").splitlines()[:1] == [f"Refs #{ISSUE}"],
         "PR repositories or issue reference differ")
    need(candidate["sha"] == HEAD and candidate["tree"]["sha"] == TREE
         and [p["sha"] for p in candidate["parents"]] == [TESTED],
         "q99 candidate tree or parent differs")
    need(checkout["sha"] == config["checkout"] and checkout["tree"]["sha"] == TREE
         and [p["sha"] for p in checkout["parents"]] == [BASE],
         "main workflow checkout is not the exact one-parent squash")
    need((run["id"], run["run_attempt"], run["head_sha"], run["head_branch"], run["event"],
          run["path"], run["status"], run["conclusion"])
         == (config["run_id"], 1, config["head"], "main", "push", WORKFLOW,
             "completed", "success"), "first main run is not completed successfully")
    linked = [(p["number"], p["head"]["sha"], p["base"]["sha"]) for p in run.get("pull_requests", [])]
    need(not linked or linked == [(PR, HEAD, BASE)], "main run PR association differs")
    jobs = {job["name"]: job for job in job_list["jobs"]}
    need(job_list["total_count"] == len(jobs) == 2 and set(jobs) == {BUILD_JOB, BROWSER_JOB},
         "main run job inventory differs")
    for name, job_id, expected_steps in (
        (BUILD_JOB, config["build_job_id"], REQUIRED_BUILD),
        (BROWSER_JOB, config["browser_job_id"], REQUIRED_BROWSER),
    ):
        job = jobs[name]
        need((job["id"], job["run_id"], job["run_attempt"], job["head_sha"],
              job["status"], job["conclusion"])
             == (job_id, config["run_id"], 1, config["head"], "completed", "success"),
             f"{name} job identity or result differs")
        steps = {step["name"]: step for step in job["steps"]}
        need(all(name in steps and steps[name]["status"] == "completed"
                 and steps[name]["conclusion"] == "success" for name in expected_steps),
             f"{name} has a missing or failed required step")
    need(listing["total_count"] == len(listing["artifacts"]) <= 100,
         "artifact listing is incomplete")
    browser = jobs[BROWSER_JOB]
    need(browser.get("started_at") and browser.get("completed_at"), "Browser job timestamps missing")
    when = lambda v: datetime.fromisoformat(v.replace("Z", "+00:00"))
    artifacts = [a for a in listing["artifacts"] if a["name"] == "surface-e2e-artifacts"
                 and when(browser["started_at"]) <= when(a["created_at"]) <= when(browser["completed_at"])]
    need(len(artifacts) == 1, "expected one artifact from the original Browser job")
    artifact = artifacts[0]
    need(artifact["workflow_run"]["id"] == config["run_id"]
         and artifact["workflow_run"]["head_sha"] == config["head"]
         and re.fullmatch(r"sha256:[0-9a-f]{64}", artifact.get("digest", ""))
         and artifact["size_in_bytes"] > 0 and not artifact["expired"],
         "artifact does not bind the exact first main attempt")
    return jobs, artifact

def verify_build_log(path, checkout):
    log = Path(path).read_text(encoding="utf-8-sig", errors="replace")
    commits = re.findall(r"git log -1 --format=%H\r?\n\S+ ([0-9a-f]{40})", log)
    tests = re.findall(r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", log)
    need(commits == [checkout] and "provenance:" in log and tests
         and all(state == "ok" and failed == "0" for state, _, failed, _ in tests),
         "build log checkout, provenance or test results differ")
    return {"checkout": checkout, "test_suites": tests,
            "rust_tests": sum(int(passed) for _, passed, _, _ in tests), "log_sha256": digest(path)}

def verify_browser_log(path, checkout):
    log = Path(path).read_text(encoding="utf-8-sig", errors="replace")
    commits = re.findall(r"git log -1 --format=%H\r?\n\S+ ([0-9a-f]{40})", log)
    need(commits == [checkout], "Browser log checkout differs")
    starts = re.findall(r"^.*?Z case ([\w-]+) \.\.\.\s*$", log, re.M)
    passed = re.findall(r"^.*?Z case ([\w-]+) \.\.\. ok \((\d+) steps, (\d+) checks,", log, re.M)
    need(starts == [r[0] for r in passed] == list(SUITES), "E2E suite order or pass list differs")
    cases = {name: (int(steps), int(checks)) for name, steps, checks in passed}
    need(cases["material"][0] == 420, "Material suite did not run 420 steps")
    material = [int(n) for n in re.findall(r"\[M(\d+)\]", log)]
    need(material == MATERIAL, "Material M1–M421 order or count differs")
    need(all(f"[M{i}]" in log for i in range(413, 422)),
         "inherited M413–M418 or q99 M419–M421 feature steps are missing")
    ime = [int(n) for n in re.findall(r"\[I(\d+)\]", log)]
    need(ime == IME, "IME suite step order differs")
    check_count = sum(checks for _, checks in cases.values())
    need(re.findall(r"e2e result: (\d+) passed; (\d+) failed; (\d+) checks", log)
         == [("8", "0", str(check_count))], "E2E result summary differs")
    need("xvfb-run -a" in log and "--use-webgpu-adapter=swiftshader" in log,
         "Browser invocation does not match the hosted headless run")
    browsers = set(re.findall(r"\bbrowser: (Chrome/\d+(?:\.\d+){3})\b", log))
    need(len(browsers) == 1, "Chrome version missing or inconsistent")
    return {"checkout": checkout, "suites": cases, "material_steps": len(MATERIAL),
            "ime_cases": len(IME), "checks": check_count,
            "browser": next(iter(browsers)), "log_sha256": digest(path)}

def extract_reports(archive_path, out):
    out.mkdir(mode=0o700)
    selected = {}
    try:
        with ZipFile(archive_path) as archive:
            for info in archive.infolist():
                path = PurePosixPath(info.filename)
                mode = (info.external_attr >> 16) & 0o170000
                need(not path.is_absolute() and ".." not in path.parts and "\\" not in info.filename
                     and mode != stat.S_IFLNK, "unsafe artifact path or symlink")
                if info.is_dir() or path.name not in MEMBERS:
                    continue
                need(path.name not in selected and info.file_size <= 8 * 1024 * 1024,
                     "duplicate or oversized report in artifact")
                selected[path.name] = info
            need(set(selected) == MEMBERS, "one or more original feature reports or PNGs are missing")
            for name, info in selected.items():
                (out / name).write_bytes(archive.read(info))
    except BadZipFile as error:
        raise ValueError("original Browser artifact is not a valid ZIP") from error

def feature_readback(root, browser):
    import sys
    sys.path.insert(0, str(HERE))
    import sys
    sys.path.insert(0, str(HERE / "tools"))
    from verify_tab_divider import verify_tab_divider
    from verify_label_fitting import verify_label_fitting
    from verify_icon_only_tabs import verify_icon_only_tabs
    from verify_app_bar_badges import verify_app_bar_badges
    from verify_keyboard_feedback import verify_keyboard_feedback
    base = json.loads((root / "browser-material.json").read_text())
    need(base.get("errors") == [] and base.get("browser") == browser,
         "base Material report has errors or a different browser")
    return {
        "M413-M414_icon_only_tabs": verify_icon_only_tabs(root, browser),
        "M415-M416_app_bar_badges": verify_app_bar_badges(root, browser),
        "M417-M418_label_fitting": verify_label_fitting(root, browser),
        "M419-M420_snackbar_keyboard_feedback": verify_keyboard_feedback(root, browser),
        "M421_tab_divider": verify_tab_divider(root, browser),
    }

def collect(config_path, manifest_path, out):
    config = json.loads(Path(config_path).read_text())
    out = Path(out).resolve()
    need(out.is_relative_to(Path("/tmp").resolve()) and not out.exists(),
         "Use a fresh collection path under /tmp.")
    need((config["pr"], config["candidate_head"], config["candidate_tree"], config["base"],
          config["checkout"], config["checkout_tree"], config["event"], config["attempt"])
         == (PR, HEAD, TREE, BASE, config["head"], TREE, "push", 1)
         and re.fullmatch(r"[0-9a-f]{40}", config["head"]),
         "Binder config pins differ")
    verify_manifest(manifest_path, config)
    meta = {
        "pull": gh(f"pulls/{PR}"), "candidate": gh(f"git/commits/{HEAD}"),
        "checkout": gh(f"git/commits/{config['checkout']}"),
        "run": gh(f"actions/runs/{config['run_id']}/attempts/1"),
        "jobs": gh(f"actions/runs/{config['run_id']}/attempts/1/jobs?per_page=100"),
        "artifact_listing": gh(f"actions/runs/{config['run_id']}/artifacts?per_page=100"),
    }
    jobs, artifact = verify_metadata(config, meta)
    out.mkdir(mode=0o700)
    (out / "metadata.json").write_text(json.dumps(meta, indent=2, sort_keys=True) + "\n")
    shutil.copy2(config_path, out / "config.json")
    shutil.copy2(manifest_path, out / "source.sha256")
    for name in ("original-run-inventory.json", "live-readback.json"):
        source = Path(config_path).parent / name
        if source.is_file():
            shutil.copy2(source, out / name)
    for name, job_id in (("build.log", config["build_job_id"]), ("browser.log", config["browser_job_id"])):
        download(f"actions/jobs/{job_id}/logs", out / name)
    build = verify_build_log(out / "build.log", config["checkout"])
    browser = verify_browser_log(out / "browser.log", config["checkout"])
    archive_path = out / "original-artifact.zip"
    download(f"actions/artifacts/{artifact['id']}/zip", archive_path)
    need(archive_path.stat().st_size == artifact["size_in_bytes"]
         and digest(archive_path) == artifact["digest"][7:], "original artifact digest or size differs")
    extracted = out / "selected-artifacts"
    extract_reports(archive_path, extracted)
    reports = feature_readback(extracted, browser["browser"])
    verified = {
        "acceptance": True, "repository": REPO, "pr": PR, "issue": ISSUE,
        "run_id": config["run_id"], "run_attempt": 1, "checkout": config["checkout"],
        "checkout_tree": config["checkout_tree"],
        "checkout_parents": [p["sha"] for p in meta["checkout"]["parents"]],
        "candidate_head": HEAD, "candidate_tree": TREE,
        "candidate_parents": [p["sha"] for p in meta["candidate"]["parents"]],
        "source_files": SOURCE_FILES, "source_manifest_sha256": SOURCE_SHA,
        "artifact_id": artifact["id"], "artifact_sha256": artifact["digest"][7:],
        "artifact_size": artifact["size_in_bytes"], "build": build,
        "browser": browser, "feature_reports": reports,
        "run_conclusion": meta["run"]["conclusion"],
        "job_conclusions": {name: jobs[name]["conclusion"] for name in (BUILD_JOB, BROWSER_JOB)},
    }
    (out / "verified.json").write_text(json.dumps(verified, indent=2, sort_keys=True) + "\n")
    files = sorted(p for p in out.rglob("*") if p.is_file() and p.name != "SHA256SUMS")
    (out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(out).as_posix()}\n" for path in files))
    print(json.dumps({"acceptance": True, "run_id": config["run_id"],
                      "artifact_id": artifact["id"], "material_steps": browser["material_steps"],
                      "seal_sha256": digest(out / "SHA256SUMS"), "collection": str(out)}, sort_keys=True))

def main():
    import argparse
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("config", type=Path)
    ap.add_argument("source_manifest", type=Path)
    ap.add_argument("out", type=Path)
    a = ap.parse_args()
    collect(a.config.resolve(strict=True), a.source_manifest.resolve(strict=True), a.out)

if __name__ == "__main__":
    main()
