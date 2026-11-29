#!/usr/bin/env python3
"""Collect and read back the original q91 Tab badges CI attempts. Read-only."""

import argparse
import hashlib
import json
import re
import runpy
import shutil
import subprocess
import tempfile
from pathlib import Path, PurePosixPath
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parent
REPO = "faberline/surface"
MATERIAL = [str(i) for i in range(1, 407) if i != 23]
IME = list(range(1, 21))
SUITES = ("smoke", "ime", "material", "bridge-native", "bridge-native-compact",
          "bridge-web", "devtools-native", "devtools-headless")
REQUIRED = {
    "build-and-behavior": (
        "Run actions/checkout@v4", "Run cargo xtask provenance", "Run cargo fmt --all --check",
        "Run cargo clippy --locked --workspace --all-targets --all-features -- -D warnings",
        "Run cargo test --locked --workspace --all-features",
        "Run cargo check --locked --target wasm32-unknown-unknown -p surface-showcase -p surface-material-gallery --all-features --lib",
        "Run cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --all-features --lib --test consumer_contract",
        "Run cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --no-default-features --lib --test consumer_contract",
    ),
    "browser-e2e": ("Run actions/checkout@v4", "Run surface-e2e", "Run actions/upload-artifact@v4"),
}
BADGE_REPORT = "material-adaptive-navigation-badges.json"
TAB_SWIPE_REPORT = "browser-material-tab-page-swipe.json"
TAB_SWIPE_PNGS = {"material-tab-page-swipe-light-preview.png", "material-tab-page-swipe-light-arrived.png", "material-tab-page-swipe-dark-rtl-200-arrived.png"}
BADGE_PNGS = {
    "material-adaptive-navigation-badges-light-medium-600.png",
    "material-adaptive-navigation-badges-light-rail-840.png",
    "material-adaptive-navigation-badges-dark-rtl-200-count.png",
    "material-adaptive-navigation-badges-dark-rtl-200-cleared.png",
}
RADIO_REPORTS = {"browser-material-radio.json", "browser-material-radio-forced.json"}
RADIO_PNGS = {"material-radio-wide-focused.png", "material-radio-compact-dark-rtl-200.png",
              "material-radio-contrast-normal.png", "material-radio-contrast-forced.png"}
SNACKBAR_REPORT = "material-snackbar-motion.json"
SNACKBAR_PNGS = {f"material-snackbar-motion-{name}.png" for name in ("light-rest", "light-exit", "dark-rtl-200")}
CHECKBOX_REPORT = "browser-material-checkbox-forced.json"
CHECKBOX_PNGS = {"material-checkbox-contrast-normal.png", "material-checkbox-forced.png"}
CHECKBOX_ERRORS_REPORT = "browser-material-checkbox-error-variants.json"
CHECKBOX_ERRORS_PNGS = {"material-checkbox-errors-wide-light.png", "material-checkbox-errors-compact-dark-rtl-200.png"}
SWITCH_REPORT = "browser-material-switch-forced.json"
SWITCH_PNGS = {"material-switch-contrast-normal.png", "material-switch-forced.png", "material-switch-contrast-restored.png"}
SWITCH_DRAG_REPORT = "browser-material-switch-thumb-drag.json"
SWITCH_DRAG_PNGS = {"material-switch-thumb-drag-compact-dark-rtl-200.png"}
TAB_REPORT = "browser-material-tabs-badges.json"
TAB_PNGS = {"material-tabs-badge-dot-light.png", "material-tabs-badge-count-light.png", "material-tabs-badge-count-dark-rtl-200.png"}
TOOLTIP_REPORT = "browser-material-tooltip-motion.json"
TOOLTIP_PNGS = {f"material-tooltip-motion-{name}.png" for name in ("baseline", "plain-entering", "plain-shown", "plain-leaving", "plain-cleared", "dark-rtl-reduced")}
MOTION_REPORT = "browser-material-badge-motion.json"
MOTION_PNGS = {f"material-badge-motion-{name}.png" for name in ("light-full", "light-exit-mid", "light-reopened", "light-cleared", "dark-rtl-200-full", "dark-rtl-200-cleared")}
EVIDENCE_NAMES = ({BADGE_REPORT, "browser-material.json", SNACKBAR_REPORT, CHECKBOX_REPORT, CHECKBOX_ERRORS_REPORT, TOOLTIP_REPORT}
                 | BADGE_PNGS | RADIO_REPORTS | RADIO_PNGS | SNACKBAR_PNGS | CHECKBOX_PNGS | CHECKBOX_ERRORS_PNGS
                 | {SWITCH_REPORT, SWITCH_DRAG_REPORT} | SWITCH_PNGS | SWITCH_DRAG_PNGS | TOOLTIP_PNGS | {TAB_REPORT, MOTION_REPORT, TAB_SWIPE_REPORT} | TAB_PNGS | MOTION_PNGS | TAB_SWIPE_PNGS)



def need(ok, message):
    if not ok:
        raise ValueError(message)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    return json.loads(path.read_text())


def write(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True, ensure_ascii=False) + "\n")


def verify_source_manifest(path, expected_sha, expected_count):
    need(sha(path) == expected_sha, "q91 source manifest digest differs")
    rows, names = {}, []
    for line in Path(path).read_text().splitlines():
        digest, name = line.split("  ", 1)
        item = PurePosixPath(name)
        need(re.fullmatch(r"[0-9a-f]{64}", digest) and item.as_posix() == name
             and not item.is_absolute() and ".." not in item.parts and name not in rows,
             f"unsafe or duplicate q91 manifest entry: {name}")
        rows[name] = digest
        names.append(name)
    need(names == sorted(names) and len(rows) == expected_count,
         "q91 source manifest count or ordering differs")
    return rows


def gh(path):
    return json.loads(subprocess.check_output(["/opt/homebrew/bin/gh", "api", "--method", "GET", f"repos/{REPO}/{path}"]))


def download(path, out):
    with out.open("xb") as stream:
        subprocess.run(["/opt/homebrew/bin/gh", "api", "--method", "GET", f"repos/{REPO}/{path}"], stdout=stream, check=True)


def config(path):
    c = read(path)
    required = {"pr_number", "branch", "event", "run_id", "run_attempt", "build_job_id", "browser_job_id",
                "head", "base", "push_parent", "checkout", "checkout_tree", "source_tree", "source_files", "source_manifest_sha256"}
    need(set(c) == required, "q91 config field set differs")
    need(isinstance(c["pr_number"], int) and c["pr_number"] > 0
         and re.fullmatch(r"[A-Za-z0-9._/-]+", c["branch"] or "")
         and c["event"] in ("push", "pull_request") and c["run_attempt"] == 1,
         "invalid actual PR, branch, event or first attempt")
    need(c["branch"] == "codex/md3-tab-page-swipe-v0191-coverage", "q91 branch differs")
    need(c["checkout_tree"] == c["source_tree"] == "dea43b705fb118653a7341e104104cfc5536095f"
         and c["source_files"] == 729, "q91 tree or inventory differs")
    need(c["pr_number"] > 0
         and c["head"] == "a9531468ab65e0d95e2b8a8fbf75a91c32af7cf9"
         and c["base"] == "499dd3979b2bf0a715bc04a290c626f85a9634c0"
         and c["source_manifest_sha256"] == "6cc39307bd15269e1465cbdd09b4cd71dceb145478a278d0b26ca6c47886f258",
         "q91 exact PR, source or manifest pin differs")
    for key in ("head", "base", "push_parent", "checkout"):
        need(re.fullmatch(r"[0-9a-f]{40}", c[key] or ""), "invalid reviewed SHA")
    need(re.fullmatch(r"[0-9a-f]{64}", c["source_manifest_sha256"] or ""),
         "invalid q91 source manifest digest")
    need(c["push_parent"] == c["base"], "q91 candidate must directly follow its reviewed base")
    expected_checkout = c["head"] if c["event"] == "push" else c["checkout"]
    need(c["checkout"] == expected_checkout, "exact original CI checkout differs")
    need(all(type(c[k]) is int and c[k] > 0 for k in ("run_id", "build_job_id", "browser_job_id")),
         "invalid reviewed run IDs")
    if c["event"] == "push":
        need(c["checkout"] == c["head"], "push checkout differs")
    return c


def metadata(c, pr, commit, run, jobs, artifact, push_parent=None):
    need(pr["number"] == c["pr_number"] and pr["head"]["sha"] == c["head"]
         and pr["head"]["ref"] == c["branch"] and pr["base"]["sha"] == c["base"]
         and pr["head"]["repo"]["full_name"] == pr["base"]["repo"]["full_name"] == REPO, "PR identity differs")
    need(commit["sha"] == c["checkout"] and commit["tree"]["sha"] == c["checkout_tree"], "CI checkout differs")
    parents = [c["base"], c["head"]] if c["event"] == "pull_request" else [c["push_parent"]]
    need([row["sha"] for row in commit["parents"]] == parents, "checkout parent order differs")
    if c["event"] == "push":
        need(push_parent is not None and push_parent["sha"] == c["base"], "candidate base receipt differs")
    need((run["id"], run["run_attempt"], run["head_sha"], run["event"], run["head_branch"], run["path"])
         == (c["run_id"], c["run_attempt"], c["head"], c["event"], c["branch"], ".github/workflows/ci.yml"), "run identity differs")
    if c["event"] == "pull_request":
        need([(x["number"], x["head"]["sha"], x["base"]["sha"]) for x in run["pull_requests"]]
             == [(c["pr_number"], c["head"], c["base"])], "run PR linkage differs")
    rows = {row["name"]: row for row in jobs["jobs"]}
    need(len(rows) == len(jobs["jobs"]) == 2 and set(rows) == set(REQUIRED), "job inventory differs")
    for name, job_id in (("build-and-behavior", c["build_job_id"]), ("browser-e2e", c["browser_job_id"])):
        job = rows[name]
        need((job["id"], job["run_id"], job["run_attempt"], job["head_sha"]) == (job_id, c["run_id"], c["run_attempt"], c["head"]), f"{name} exact job ID differs")
        if run["status"] == "completed" and run["conclusion"] == "success":
            steps = {x["name"]: x for x in job["steps"]}
            need(job["status"] == "completed" and job["conclusion"] == "success"
                 and all(x in steps and steps[x]["status"] == "completed" and steps[x]["conclusion"] == "success" for x in REQUIRED[name]), f"{name} step failed")
    if artifact is not None:
        need(artifact["name"] == "surface-e2e-artifacts" and not artifact["expired"]
             and artifact["workflow_run"]["id"] == c["run_id"]
             and artifact["workflow_run"]["head_sha"] == c["head"]
             and re.fullmatch(r"sha256:[0-9a-f]{64}", artifact["digest"])
             and artifact["size_in_bytes"] > 0, "uploaded artifact receipt differs")


def selected_members(bundle):
    """Select each required original exactly once; never accept unsafe paths."""
    members = {}
    for entry in bundle.infolist():
        path = PurePosixPath(entry.filename)
        if path.name in EVIDENCE_NAMES:
            need(not path.is_absolute() and ".." not in path.parts
                 and path.name not in members and not entry.is_dir(),
                 "unsafe or duplicate original asset")
            members[path.name] = entry
    need(set(members) == EVIDENCE_NAMES, "original component evidence is missing")
    return members


def candidate_identity(c, candidate):
    need(candidate["sha"] == c["head"] and candidate["tree"]["sha"] == c["source_tree"]
         and [row["sha"] for row in candidate["parents"]] == [c["base"]],
         "candidate commit identity, tree, or direct base differs")


def tool_inventory(folder):
    sums = folder / "TOOLS.sha256"
    need(sums.is_file(), "browser tool manifest is missing")
    rows = {}
    for line in sums.read_text().splitlines():
        digest, name = line.split("  ", 1)
        path = PurePosixPath(name)
        need(re.fullmatch(r"[0-9a-f]{64}", digest) and not path.is_absolute()
             and ".." not in path.parts and name not in rows, "unsafe browser tool manifest")
        rows[name] = digest
    actual = {p.relative_to(folder).as_posix() for p in folder.rglob("*") if p.is_file()}
    need(set(rows).issubset(actual) and all(sha(folder / name) == digest for name, digest in rows.items()),
         "browser tool files differ from their sealed manifest")


def browser_reader():
    import sys
    sys.path.insert(0, str(ROOT))
    try:
        module = runpy.run_path(str(ROOT / "browser.py"))
        radio = runpy.run_path(str(ROOT / "verify_radio_contrast.py"))
        journey = runpy.run_path(str(ROOT / "verify_radio_journey.py"))
        snackbar = runpy.run_path(str(ROOT / "verify_snackbar_motion.py"))
        checkbox = runpy.run_path(str(ROOT / "verify_checkbox_contrast.py"))
        checkbox_errors = runpy.run_path(str(ROOT / "verify_checkbox_errors.py"))
        switch = runpy.run_path(str(ROOT / "verify_switch_contrast.py"))
        switch_drag = runpy.run_path(str(ROOT / "verify_switch_drag.py"))
        tooltip = runpy.run_path(str(ROOT / "verify_tooltip_motion.py"))
        tab_badges = runpy.run_path(str(ROOT / "verify_tab_badges.py"))
        badge_motion = runpy.run_path(str(ROOT / "verify_badge_motion.py"))
        tab_swipe = runpy.run_path(str(ROOT / "verify_tab_page_swipe.py"))
    finally:
        sys.path.remove(str(ROOT))
    def verify(folder):
        base = read(folder / "browser-material.json")
        radio_report = read(folder / "browser-material-radio.json")
        need(radio_report.get("adapter") == {"vendor": "google", "architecture": "swiftshader", "isFallbackAdapter": True}
             and radio_report.get("browser") == base.get("browser") and radio_report.get("errors") == []
             and base.get("errors") == [], "actual SwiftShader report differs")
        return {
            "adaptive_navigation_badges": module["verify_adaptive_badges"](folder, base),
            "radio_contrast": radio["verify_radio"](folder, base["browser"]),
            "radio_journey": journey["verify_radio_journey"](folder, base["browser"]),
            "snackbar_motion": snackbar["verify_motion"](folder, base["browser"]),
            "checkbox_forced_colors": checkbox["verify_checkbox"](folder, base["browser"]),
            "checkbox_error_variants": checkbox_errors["verify_checkbox_errors"](folder, base["browser"]),
            "switch_forced_colors": switch["verify_switch"](folder, base["browser"]),
            "switch_thumb_drag": switch_drag["verify_drag"](folder, base["browser"]),
            "tooltip_motion": tooltip["verify_tooltip"](folder, base["browser"]),
            "tab_badges": tab_badges["verify_tab_badges"](folder, base["browser"]),
            "badge_motion": badge_motion["verify_badge_motion"](folder, base["browser"]),
            "tab_page_swipe": tab_swipe["verify_tab_page_swipe"](folder, base["browser"]),
        }
    return verify


def check_logs(c, build, browser):
    for log in (build, browser):
        need(re.findall(r"git log -1 --format=%H\r?\n\S+ ([0-9a-f]{40})", log) == [c["checkout"]], "logged checkout SHA differs")
    tests = re.findall(r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", build)
    need("provenance:" in build and tests and all(status == "ok" and failed == "0" for status, _, failed, _ in tests), "Rust build receipts failed")
    starts = re.findall(r"^.*?Z case ([\w-]+) \.\.\.\s*$", browser, re.M)
    passed = re.findall(r"^.*?Z case ([\w-]+) \.\.\. ok \((\d+) steps, (\d+) checks,", browser, re.M)
    need(starts == [row[0] for row in passed] == list(SUITES), "eight Linux suite order differs")
    cases = {name: (int(steps), int(checks)) for name, steps, checks in passed}
    total = sum(value[1] for value in cases.values())
    need(cases["material"][0] == len(MATERIAL)
         and [int(n) for n in re.findall(r"\[M(\d+)\]", browser)] == [int(n) for n in MATERIAL], "405 Material steps differ")
    need([int(n) for n in re.findall(r"\[I(\d+)\]", browser)] == IME, "20 ordered IME cases differ")
    need(re.findall(r"e2e result: (\d+) passed; (\d+) failed; (\d+) checks", browser) == [("8", "0", str(total))]
         and "xvfb-run -a" in browser and "--use-webgpu-adapter=swiftshader" in browser, "Linux headless result differs")
    versions = set(re.findall(r"\bbrowser: (Chrome/[0-9]+(?:\.[0-9]+){3})\b", browser))
    need(len(versions) == 1, "Chrome build differs across suite")
    return {"rust_test_results": tests, "suites": cases, "material_steps": len(MATERIAL), "ime_cases": len(IME), "checks": total, "browser": next(iter(versions))}


def verify_package(folder, expected_config_sha, expected_manifest_sha=None):
    need(sha(folder / "config.json") == expected_config_sha, "config SHA differs")
    if expected_manifest_sha:
        need(sha(folder / "SHA256SUMS") == expected_manifest_sha, "package manifest SHA differs")
    entries = {}
    for line in (folder / "SHA256SUMS").read_text().splitlines():
        digest, name = line.split("  ", 1)
        p = PurePosixPath(name)
        need(re.fullmatch(r"[0-9a-f]{64}", digest) and not p.is_absolute() and ".." not in p.parts and name not in entries, "unsafe manifest")
        entries[name] = digest
    actual = {p.relative_to(folder).as_posix() for p in folder.rglob("*") if p.is_file() and p.name != "SHA256SUMS"}
    need(actual == set(entries) and all(not (folder / n).is_symlink() and sha(folder / n) == d for n, d in entries.items()), "package content differs from sealed inventory")
    c = config(folder / "config.json")
    source_manifest = folder / "source-q91-corrected.sha256"
    need(source_manifest.is_file(), "packaged q91 source inventory is missing")
    verify_source_manifest(source_manifest, c["source_manifest_sha256"], c["source_files"])
    tool_inventory(folder)
    run, jobs, artifact = (read(folder / f"{n}.json") for n in ("run", "jobs", "artifact"))
    ancestry_path = folder / "push-parent.json"
    ancestry = read(ancestry_path) if ancestry_path.exists() else None
    candidate_identity(c, read(folder / "candidate.json"))
    metadata(c, read(folder / "pr.json"), read(folder / "checkout.json"), run, jobs, artifact if artifact else None, ancestry)
    need(run["status"] == "completed", "attempt is not terminal")
    if run["conclusion"] != "success":
        receipt = read(folder / "outcome.json")
        need(receipt["conclusion"] == run["conclusion"] and receipt["scope"] == "terminal original GitHub attempt; no passing claim", "failure outcome receipt differs")
        return receipt
    logs = check_logs(c, (folder / "build.log").read_text(), (folder / "browser.log").read_text())
    selected = folder / "selected"
    proof = browser_reader()(selected)
    receipt = read(folder / "verified.json")
    need(receipt == json.loads(json.dumps({"scope": "original GitHub artifact ZIP retained byte-for-byte; its SHA and size matched before selected originals were verified", "artifact_id": artifact["id"], "artifact_digest": artifact["digest"], "artifact_size_in_bytes": artifact["size_in_bytes"], "config_sha256": expected_config_sha, "logs": logs, "proof": proof})), "success receipt differs")
    return receipt


def collect(config_path, source_manifest_path, output):
    c = config(config_path)
    source_manifest_path = source_manifest_path.resolve(strict=True)
    need(source_manifest_path.is_relative_to(Path("/tmp").resolve()), "source manifest must remain under /tmp")
    verify_source_manifest(source_manifest_path, c["source_manifest_sha256"], c["source_files"])
    output = output.resolve()
    need(output.is_relative_to(Path("/tmp").resolve()) and not output.exists(), "output must be a fresh /tmp path")
    pr = gh(f"pulls/{c['pr_number']}")
    candidate = gh(f"git/commits/{c['head']}")
    candidate_identity(c, candidate)
    commit = gh(f"git/commits/{c['checkout']}")
    push_parent = gh(f"git/commits/{c['push_parent']}") if c["event"] == "push" else None
    run = gh(f"actions/runs/{c['run_id']}/attempts/{c['run_attempt']}")
    jobs = gh(f"actions/runs/{c['run_id']}/attempts/{c['run_attempt']}/jobs?per_page=100")
    listing = gh(f"actions/runs/{c['run_id']}/artifacts?per_page=100")
    matches = [a for a in listing["artifacts"] if a["name"] == "surface-e2e-artifacts"]
    need(len(matches) <= 1, "duplicate uploaded artifacts")
    artifact = matches[0] if matches else None
    metadata(c, pr, commit, run, jobs, artifact, push_parent)
    need(run["status"] == "completed", "wait for this original attempt to finish; no new run was started")
    output.mkdir(mode=0o700)
    shutil.copyfile(config_path, output / "config.json")
    rows = [("pr", pr), ("candidate", candidate), ("checkout", commit), ("run", run), ("jobs", jobs), ("artifact", artifact or {})]
    if push_parent is not None: rows.append(("push-parent", push_parent))
    for name, value in rows:
        write(output / f"{name}.json", value)
    for name, job_id in (("build", c["build_job_id"]), ("browser", c["browser_job_id"])):
        with (output / f"{name}.log").open("xb") as stream:
            subprocess.run(["/opt/homebrew/bin/gh", "api", "--method", "GET", f"repos/{REPO}/actions/jobs/{job_id}/logs"], stdout=stream, check=True)
    if run["conclusion"] != "success":
        write(output / "outcome.json", {"scope": "terminal original GitHub attempt; no passing claim", "conclusion": run["conclusion"], "logs_sha256": {"build": sha(output / "build.log"), "browser": sha(output / "browser.log")}})
    else:
        need(artifact is not None, "successful E2E run has no uploaded artifact")
        logs = check_logs(c, (output / "build.log").read_text(), (output / "browser.log").read_text())
        selected = output / "selected"
        selected.mkdir()
        with tempfile.TemporaryDirectory(prefix="surface-tab-page-swipe-v0191-original-zip-", dir="/tmp") as temporary:
            archive = Path(temporary) / "original.zip"
            download(f"actions/artifacts/{artifact['id']}/zip", archive)
            need(sha(archive) == artifact["digest"][7:] and archive.stat().st_size == artifact["size_in_bytes"], "original uploaded artifact ZIP SHA or size differs")
            shutil.copyfile(archive, output / "original-artifact.zip")
            with ZipFile(archive) as bundle:
                for name, entry in selected_members(bundle).items():
                    (selected / name).write_bytes(bundle.read(entry))
        proof = browser_reader()(selected)
        write(output / "verified.json", {"scope": "original GitHub artifact ZIP retained byte-for-byte; its SHA and size matched before selected originals were verified", "artifact_id": artifact["id"], "artifact_digest": artifact["digest"], "artifact_size_in_bytes": artifact["size_in_bytes"], "config_sha256": sha(config_path), "logs": logs, "proof": proof})
    shutil.copyfile(ROOT / "hosted.py", output / "hosted.py")
    shutil.copyfile(source_manifest_path, output / "source-q91-corrected.sha256")
    shutil.copyfile(ROOT / "TOOLS.sha256", output / "TOOLS.sha256")
    for line in (ROOT / "TOOLS.sha256").read_text().splitlines():
        _, name = line.split("  ", 1)
        shutil.copyfile(ROOT / name, output / name)
    manifest = output / "SHA256SUMS"
    manifest.write_text("".join(f"{sha(p)}  {p.relative_to(output).as_posix()}\n" for p in sorted(output.rglob("*")) if p.is_file() and p != manifest))
    return verify_package(output, sha(config_path), sha(manifest))


def main():
    p = argparse.ArgumentParser()
    mode = p.add_mutually_exclusive_group(required=True)
    mode.add_argument("--collect", type=Path)
    mode.add_argument("--verify", type=Path)
    p.add_argument("--config", type=Path)
    p.add_argument("--source-manifest", type=Path)
    p.add_argument("--config-sha", required=True)
    p.add_argument("--manifest-sha")
    a = p.parse_args()
    if a.collect:
        need(a.config is not None and a.source_manifest is not None,
             "collection needs the exact run config and q91 source manifest")
        need(re.fullmatch(r"[0-9a-f]{64}", a.config_sha or "") and sha(a.config) == a.config_sha,
             "reviewed config SHA differs")
        result = collect(a.config, a.source_manifest, a.collect)
    else:
        need(a.manifest_sha is not None, "offline readback needs the package SHA256SUMS digest")
        result = verify_package(a.verify.resolve(), a.config_sha, a.manifest_sha)
    print(json.dumps(result, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
