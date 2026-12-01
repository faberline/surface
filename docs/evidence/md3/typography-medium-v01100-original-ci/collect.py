#!/usr/bin/env python3
"""Collect and independently read back one exact q100 first CI attempt."""
import argparse
import hashlib
import json
import re
import shutil
import stat
import subprocess
import sys
from datetime import datetime
from pathlib import Path, PurePosixPath
from zipfile import BadZipFile, ZipFile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "tools"))
GH = "/opt/homebrew/bin/gh"
REPO = "faberline/surface"
BASE = "39149874144ba4a739e14a611232ce99156addde"
TESTED = "7376bcf2ba3ca8b95f2697d1e156de41191dadc8"
TESTED_TREE = "05cf479c301c2943817bfb1125cdd1f21af7d478"
HEAD = "e8c33b93c3449e51d8c1722faac7e0b65a47d0cc"
HEAD_TREE = "d8e1592e911852a11a19fe0987132aec7b4b557d"
BRANCH = "codex/typography-medium-v01100"
MANIFEST_SHA = "76876a21fcb2f0a2e3b6fe11700ae316375a5e4c4ac1f63a9903e652df358f60"
SOURCE_FILES = 737
PATCH_FILES = ["docs/material-coverage.json", "docs/material.md"]
WORKFLOW = ".github/workflows/ci.yml"
BUILD_JOB, BROWSER_JOB = "build-and-behavior", "browser-e2e"
SUITES = ("smoke", "ime", "material", "bridge-native", "bridge-native-compact",
          "bridge-web", "devtools-native", "devtools-headless")
MATERIAL = [i for i in range(1, 422) if i != 23]
IME = list(range(1, 21))
REQUIRED_BUILD_STEPS = (
    "Run actions/checkout@v4", "Run cargo xtask provenance", "Run cargo fmt --all --check",
    "Run cargo clippy --locked --workspace --all-targets --all-features -- -D warnings",
    "Run cargo test --locked --workspace --all-features",
    "Run cargo check --locked --target wasm32-unknown-unknown -p surface-showcase -p surface-material-gallery --all-features --lib",
    "Run cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --all-features --lib --test consumer_contract",
    "Run cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --no-default-features --lib --test consumer_contract",
)
REQUIRED_BROWSER_STEPS = ("Run actions/checkout@v4", "Run surface-e2e", "Run actions/upload-artifact@v4")
BROWSER_REPORT = "browser-material.json"
LABEL_REPORT = "browser-material-tab-label-fitting.json"
ICON_REPORT = "browser-material-tab-icon-only.json"
ICON_PNGS = ("material-tabs-icon-only-fixed-light.png", "material-tabs-icon-only-scroll-dark-rtl-200.png")
APP_REPORT = "browser-material-app-bar-badges.json"
APP_PNGS = tuple(f"material-app-bar-badges-{profile}-{state}.png"
                 for profile in ("light", "dark-rtl-200") for state in ("pending", "dot", "cleared"))
SNACK_REPORT = "material-snackbar-keyboard-feedback.json"
SNACK_PNGS = ("material-snackbar-shortcut-action.png", "material-snackbar-inline-before.png",
              "material-snackbar-inline-after.png")
DIVIDER_REPORT = "material-tabs-divider.json"
DIVIDER_PNGS = ("material-tabs-divider-light.png", "material-tabs-divider-dark.png")
TYPOGRAPHY_REPORT = "material-typography-font-weight.json"
TYPOGRAPHY_PNGS = ("material-typography-font-weight-wide-light.png",
                   "material-typography-font-weight-compact-dark.png")
MEMBERS = {
    BROWSER_REPORT, LABEL_REPORT, ICON_REPORT, APP_REPORT, SNACK_REPORT,
    DIVIDER_REPORT, TYPOGRAPHY_REPORT,
    "material-tabs-fitting-wide-light-200.png", "material-tabs-fitting-compact-dark-rtl-200.png",
    *ICON_PNGS, *APP_PNGS, *SNACK_PNGS, *DIVIDER_PNGS, *TYPOGRAPHY_PNGS,
}
MAX_MEMBER = 8 * 1024 * 1024

def need(ok, message):
    if not ok:
        raise ValueError(message)

def data(path):
    return json.loads(Path(path).read_text())

def dump(path, value):
    Path(path).write_text(json.dumps(value, indent=2, sort_keys=True, ensure_ascii=False) + "\n")

def digest(path):
    h = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()

def gh(path):
    return json.loads(subprocess.check_output([GH, "api", "--method", "GET", f"repos/{REPO}/{path}"]))

def gh_download(path, output):
    with Path(output).open("xb") as stream:
        result = subprocess.run([GH, "api", "--method", "GET", f"repos/{REPO}/{path}"],
                                stdout=stream, stderr=subprocess.PIPE, check=False)
    need(result.returncode == 0, "GitHub download failed: " + result.stderr.decode(errors="replace"))

def valid_manifest(path, config):
    path = Path(path)
    need(digest(path) == MANIFEST_SHA == config["source_manifest_sha256"], "q100 submitted source manifest differs")
    rows = path.read_text().splitlines()
    names = []
    for row in rows:
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", row)
        need(match is not None, "source manifest row is malformed")
        rel = PurePosixPath(match[2])
        need(rel.as_posix() == match[2] and not rel.is_absolute() and ".." not in rel.parts,
             "source manifest contains an unsafe path")
        names.append(rel.as_posix())
    need(len(rows) == SOURCE_FILES == config["source_files"] and names == sorted(set(names)),
         "q100 source manifest count or order differs")

def pin_pull(pr, config):
    need((pr["number"], pr["state"], pr["head"]["sha"], pr["head"]["ref"],
          pr["base"]["sha"], pr["base"]["ref"], pr["head"]["repo"]["full_name"],
          pr["base"]["repo"]["full_name"]) ==
         (config["pr"], "open", HEAD, BRANCH, BASE, "main", REPO, REPO), "live PR or base pins differ")
    need((pr.get("body") or "").splitlines()[:1] == [f"Refs #{config['issue']}"],
         "PR body does not start with its exact Refs line")

def linked(run, config):
    return [(row["number"], row["head"]["sha"], row["base"]["sha"])
            for row in run.get("pull_requests", [])] == [(config["pr"], HEAD, BASE)]

def check_metadata(config, meta):
    pin_pull(meta["pull"], config)
    candidate, tested, checkout = meta["candidate"], meta["tested"], meta["checkout"]
    need(candidate["sha"] == HEAD and candidate["tree"]["sha"] == HEAD_TREE
         and [p["sha"] for p in candidate["parents"]] == [TESTED], "candidate commit/tree/parent differs")
    need(tested["sha"] == TESTED and tested["tree"]["sha"] == TESTED_TREE
         and [p["sha"] for p in tested["parents"]] == [BASE], "tested q100 source ancestry differs")
    compare = meta["compare"]
    need(compare["status"] == "ahead" and [f["filename"] for f in compare.get("files", [])] == PATCH_FILES,
         "candidate differs from the tested source beyond its two evidence docs")
    expected_parents = [TESTED] if config["event"] == "push" else [BASE, HEAD]
    need(checkout["sha"] == config["checkout"] and checkout["tree"]["sha"] == HEAD_TREE
         and [p["sha"] for p in checkout["parents"]] == expected_parents,
         "actual GitHub checkout identity or ancestry differs")
    need(config["checkout_tree"] == HEAD_TREE, "config checkout tree differs from candidate tree")
    run = meta["run"]
    need((run["id"], run["run_attempt"], run["head_sha"], run["head_branch"], run["event"], run["path"],
          run["status"], run["conclusion"]) ==
         (config["run_id"], 1, HEAD, BRANCH, config["event"], WORKFLOW, "completed", "success"),
         "workflow run is not the exact successful first attempt")
    need(run["head_repository"]["full_name"] == run["repository"]["full_name"] == REPO
         and linked(meta["bound_run"], config), "run repository or original bound PR association differs")
    need(all(row["number"] == config["pr"] and row["base"]["sha"] == BASE
             and row["head"]["ref"] == BRANCH for row in run.get("pull_requests", [])),
         "current run association points to another PR, base, or branch")
    jobs = meta["jobs"]["jobs"]
    by_name = {job["name"]: job for job in jobs}
    need(meta["jobs"]["total_count"] == len(jobs) == 2 and set(by_name) == {BUILD_JOB, BROWSER_JOB},
         "workflow job inventory differs")
    for name, job_id in ((BUILD_JOB, config["build_job_id"]), (BROWSER_JOB, config["browser_job_id"])):
        job = by_name[name]
        need((job["id"], job["run_id"], job["run_attempt"], job["head_sha"], job["status"], job["conclusion"])
             == (job_id, config["run_id"], 1, HEAD, "completed", "success"),
             f"{name} job identity or result differs")
        steps = {step["name"]: step for step in job["steps"]}
        required = REQUIRED_BUILD_STEPS if name == BUILD_JOB else REQUIRED_BROWSER_STEPS
        need(all(step in steps and steps[step]["status"] == "completed" and steps[step]["conclusion"] == "success"
                 for step in required), f"{name} required workflow step failed or is absent")
    listing = meta["artifact_listing"]
    need(listing["total_count"] == len(listing["artifacts"]) <= 100, "artifact listing is incomplete")
    browser_job = by_name[BROWSER_JOB]
    start, end = browser_job.get("started_at"), browser_job.get("completed_at")
    need(start and end, "Browser job times are missing")
    parse_time = lambda value: datetime.fromisoformat(value.replace("Z", "+00:00"))
    artifacts = [item for item in listing["artifacts"] if item["name"] == "surface-e2e-artifacts"
                 and parse_time(start) <= parse_time(item["created_at"]) <= parse_time(end)]
    need(len(artifacts) == 1, "expected one original Browser artifact for this job")
    artifact = artifacts[0]
    need(artifact["workflow_run"]["id"] == config["run_id"]
         and artifact["workflow_run"]["head_sha"] == HEAD
         and re.fullmatch(r"sha256:[0-9a-f]{64}", artifact.get("digest", ""))
         and artifact["size_in_bytes"] > 0 and not artifact["expired"],
         "Browser artifact does not bind the exact first attempt")
    return by_name, artifact

def read_hosted_log(path, checkout):
    log = Path(path).read_text(encoding="utf-8-sig", errors="replace")
    commits = re.findall(r"git log -1 --format=%H\r?\n\S+ ([0-9a-f]{40})", log)
    need(commits == [checkout], "hosted Browser log checkout does not match GitHub checkout")
    starts = re.findall(r"^.*?Z case ([\w-]+) \.\.\.\s*$", log, re.M)
    passed = re.findall(r"^.*?Z case ([\w-]+) \.\.\. ok \((\d+) steps, (\d+) checks,", log, re.M)
    need(starts == [row[0] for row in passed] == list(SUITES), "hosted E2E suite order or pass set differs")
    cases = {name: (int(steps), int(checks)) for name, steps, checks in passed}
    need(cases["material"][0] == len(MATERIAL), "expected 420 Material steps")
    material = [int(value) for value in re.findall(r"\[M(\d+)\]", log)]
    need(material == MATERIAL, "Material M1–M421 sequence is missing, repeated, or out of order")
    need(all(f"[M{i}]" in log for i in range(413, 422)), "inherited Tabs/focus checks M413–M421 are missing")
    ime = [int(value) for value in re.findall(r"\[I(\d+)\]", log)]
    need(ime == IME, "IME sequence differs")
    checks = sum(value[1] for value in cases.values())
    result = re.findall(r"e2e result: (\d+) passed; (\d+) failed; (\d+) checks", log)
    need(result == [("8", "0", str(checks))], "hosted E2E summary differs from suite totals")
    need("xvfb-run -a" in log and "--use-webgpu-adapter=swiftshader" in log,
         "hosted Browser adapter/display invocation differs")
    browsers = set(re.findall(r"\bbrowser: (Chrome/[0-9]+(?:\.[0-9]+){3})\b", log))
    need(len(browsers) == 1, "Chrome identity is missing or inconsistent")
    return {"checkout": checkout, "suites": cases, "material_steps": len(MATERIAL),
            "ime_cases": len(IME), "checks": checks, "browser": next(iter(browsers)),
            "log_sha256": digest(path)}

def build_log_readback(path, checkout):
    log = Path(path).read_text(encoding="utf-8-sig", errors="replace")
    commits = re.findall(r"git log -1 --format=%H\r?\n\S+ ([0-9a-f]{40})", log)
    tests = re.findall(r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", log)
    need(commits == [checkout] and "provenance:" in log and tests
         and all(status == "ok" and failed == "0" for status, _, failed, _ in tests),
         "build log checkout, provenance or test results differ")
    return {"checkout": checkout, "rust_tests": sum(int(passed) for _, passed, _, _ in tests),
            "test_results": tests, "log_sha256": digest(path)}

def selected_members(archive):
    selected = {}
    for info in archive.infolist():
        rel = PurePosixPath(info.filename)
        mode = (info.external_attr >> 16) & 0o170000
        need(not rel.is_absolute() and ".." not in rel.parts and "\\" not in info.filename
             and mode != stat.S_IFLNK, "original ZIP contains an unsafe path or symlink")
        if info.is_dir() or rel.name not in MEMBERS:
            continue
        need(rel.name not in selected, f"duplicate selected ZIP member: {rel.name}")
        need(info.file_size <= MAX_MEMBER, f"selected artifact member too large: {rel.name}")
        selected[rel.name] = info
    need(set(selected) == MEMBERS, "one or more inherited/q100 reports or original PNGs are missing")
    return selected

def run_offline_readers(root, browser):
    from verify_label_fitting import verify_label_fitting
    from verify_keyboard_feedback import verify_keyboard_feedback
    from verify_tab_divider import verify_tab_divider
    from verify_icon_only_tabs import verify_icon_only_tabs
    from verify_app_bar_badges import verify_app_bar_badges
    from verify_typography import verify_typography
    base = data(root / BROWSER_REPORT)
    need(base.get("errors") == [] and re.fullmatch(r"Chrome/[0-9]+(?:\.[0-9]+){3}", base.get("browser", "")),
         "base Material report has errors or invalid Browser identity")
    need(base["browser"] == browser, "report Browser differs from hosted log")
    return {
        "inherited_label_fitting_M417_M418": verify_label_fitting(root, browser),
        "inherited_keyboard_feedback_M419_M420": verify_keyboard_feedback(root, browser),
        "inherited_tabs_divider_M421": verify_tab_divider(root, browser),
        "inherited_icon_only_tabs_M413_M414": verify_icon_only_tabs(root, browser),
        "inherited_app_bar_badges_M415_M416": verify_app_bar_badges(root, browser),
        "q100_three_weight_typography_M383_M384": verify_typography(root, browser),
        "base_material": {"browser": base["browser"], "errors": base["errors"]},
    }

def collection(config_path, manifest_path, out):
    config = data(config_path)
    need((config.get("head"), config.get("head_tree"), config.get("branch"), config.get("source_manifest_sha256"))
         == (HEAD, HEAD_TREE, BRANCH, MANIFEST_SHA), "submitted q100 pins differ")
    need(config["tested_head"] == TESTED and config["tested_tree"] == TESTED_TREE
         and config["base"] == BASE and config["head_tree"] == config["checkout_tree"],
         "q100 bind config pins differ")
    out = Path(out).resolve()
    need(out.is_relative_to(Path("/tmp").resolve()) and not out.exists(), "use a fresh output path under /tmp")
    valid_manifest(manifest_path, config)
    bound = data(Path(config_path).parent / "live-readback.json")
    need(bound["run"]["id"] == config["run_id"] and bound["run"]["run_attempt"] == 1
         and linked(bound["run"], config), "original binding run differs")
    meta = {
        "pull": bound["pr"], "bound_run": bound["run"],
        "candidate": gh(f"git/commits/{HEAD}"),
        "tested": gh(f"git/commits/{TESTED}"),
        "compare": gh(f"compare/{TESTED}...{HEAD}"),
        "checkout": gh(f"git/commits/{config['checkout']}"),
        "run": gh(f"actions/runs/{config['run_id']}/attempts/1"),
        "jobs": gh(f"actions/runs/{config['run_id']}/attempts/1/jobs?per_page=100"),
        "artifact_listing": gh(f"actions/runs/{config['run_id']}/artifacts?per_page=100"),
    }
    jobs, artifact = check_metadata(config, meta)
    out.mkdir(mode=0o700)
    dump(out / "metadata.json", meta)
    shutil.copy2(config_path, out / "config.json")
    shutil.copy2(manifest_path, out / "source.sha256")
    for name, job_id in (("build.log", config["build_job_id"]), ("browser.log", config["browser_job_id"])):
        gh_download(f"actions/jobs/{job_id}/logs", out / name)
    build = build_log_readback(out / "build.log", config["checkout"])
    browser = read_hosted_log(out / "browser.log", config["checkout"])
    archive_path = out / "original-artifact.zip"
    gh_download(f"actions/artifacts/{artifact['id']}/zip", archive_path)
    need(archive_path.stat().st_size == artifact["size_in_bytes"]
         and digest(archive_path) == artifact["digest"][7:],
         "downloaded original ZIP digest/size differs from GitHub metadata")
    extracted = out / "selected-artifacts"
    extracted.mkdir(mode=0o700)
    try:
        with ZipFile(archive_path) as archive:
            selected = selected_members(archive)
            for name, info in selected.items():
                (extracted / name).write_bytes(archive.read(info))
    except BadZipFile as error:
        raise ValueError("original artifact is not a valid ZIP") from error
    reports = run_offline_readers(extracted, browser["browser"])
    verified = {
        "acceptance": True, "phase": config["event"], "repository": REPO,
        "pr_number": config["pr"], "issue_number": config["issue"], "branch": BRANCH,
        "base": BASE, "run_id": config["run_id"], "run_attempt": 1,
        "build_job_id": config["build_job_id"], "browser_job_id": config["browser_job_id"],
        "checkout": config["checkout"], "checkout_tree": HEAD_TREE,
        "checkout_parents": [p["sha"] for p in meta["checkout"]["parents"]],
        "candidate_parents": [p["sha"] for p in meta["candidate"]["parents"]],
        "candidate_head": HEAD, "candidate_tree": HEAD_TREE,
        "changed_files": [f["filename"] for f in meta["compare"].get("files", [])],
        "source_manifest_sha256": MANIFEST_SHA, "artifact_id": artifact["id"],
        "artifact_sha256": artifact["digest"][7:], "artifact_size": artifact["size_in_bytes"],
        "run_conclusion": meta["run"]["conclusion"],
        "job_conclusions": {name: jobs[name]["conclusion"] for name in (BUILD_JOB, BROWSER_JOB)},
        "build": build, "browser": browser, "reports": reports,
    }
    dump(out / "verified.json", verified)
    files = sorted(path for path in out.rglob("*") if path.is_file() and path.name != "SHA256SUMS")
    (out / "SHA256SUMS").write_text("".join(f"{digest(path)}  {path.relative_to(out).as_posix()}\n" for path in files))
    print(json.dumps({"acceptance": True, "phase": config["event"], "run_id": config["run_id"],
                      "artifact_id": artifact["id"], "material_steps": browser["material_steps"],
                      "seal_sha256": digest(out / "SHA256SUMS"), "collection": str(out)}, sort_keys=True))

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("config", type=Path)
    parser.add_argument("source_manifest", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    collection(args.config.resolve(strict=True), args.source_manifest.resolve(strict=True), args.out)

if __name__ == "__main__":
    main()
