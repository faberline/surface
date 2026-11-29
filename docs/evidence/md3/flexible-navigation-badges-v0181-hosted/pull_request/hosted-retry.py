#!/usr/bin/env python3
"""Read-only q81 attempt-2 collector; reuses the frozen attempt-1 verifier."""
import argparse
import hashlib
import json
import re
import runpy
import shutil
import subprocess
import tempfile
from datetime import datetime
from pathlib import Path, PurePosixPath
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parent
REPO = "faberline/surface"
HEAD = "4203ba1ec681eff3f0a56e87aee47b2596584157"
BASE = "15fe1b69f9e09de612f47a95fb5a5a61bbf55337"
TREE = "7003aaa98b356de153c57cdcfc195cc0f7ef476d"
BRANCH = "codex/md3-flexible-nav-badges-v0181"
SUITES = ("build-and-behavior", "browser-e2e")
REQUIRED = runpy.run_path(str(ROOT / "hosted.py"))["REQUIRED"]


def need(ok, message):
    if not ok:
        raise ValueError(message)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    return json.loads(path.read_text())


def write(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True, ensure_ascii=False) + "\n")


def gh(path):
    return json.loads(subprocess.check_output(["/opt/homebrew/bin/gh", "api", "--method", "GET", f"repos/{REPO}/{path}"]))


def get(path, output):
    with output.open("xb") as stream:
        subprocess.run(["/opt/homebrew/bin/gh", "api", "--method", "GET", f"repos/{REPO}/{path}"], stdout=stream, check=True)


def config(path, expected_sha):
    need(re.fullmatch(r"[0-9a-f]{64}", expected_sha or "") and sha(path) == expected_sha, "config digest differs")
    value = read(path)
    required = {"pr_number", "branch", "run_id", "attempt1_build_job_id", "attempt1_browser_job_id",
                "attempt2_build_job_id", "attempt2_browser_job_id", "head", "base", "checkout", "head_tree", "source_tree",
                "source_files", "source_manifest_sha256"}
    need(set(value) == required, "attempt-2 config fields differ")
    need(value["pr_number"] == 257 and value["branch"] == BRANCH, "q81 PR or branch differs")
    need(value["head"] == HEAD and value["base"] == BASE and value["checkout"].lower() == value["checkout"], "q81 lineage differs")
    need(value["head_tree"] == value["source_tree"] == TREE, "q81 tree differs")
    need(value["source_files"] == 714 and value["source_manifest_sha256"] == "dfc49a42c1aebd7e1aed300fdf1495857fbd42eded398426d0f894a17a1d951c", "q81 manifest differs")
    for key in ("run_id", "attempt1_build_job_id", "attempt1_browser_job_id", "attempt2_build_job_id", "attempt2_browser_job_id", "source_files"):
        need(type(value[key]) is int and value[key] > 0, f"invalid {key}")
    for key in ("head", "base", "checkout"):
        need(re.fullmatch(r"[0-9a-f]{40}", value[key]), f"invalid {key} SHA")
    need(value["attempt1_browser_job_id"] != value["attempt2_browser_job_id"]
         and value["attempt1_build_job_id"] != value["attempt2_build_job_id"], "attempt-2 jobs must be distinct")
    return value


def check_job(job, run_id, job_id, attempt, head, name, conclusion):
    need((job["id"], job["run_id"], job["run_attempt"], job["head_sha"], job["name"], job["status"], job["conclusion"])
         == (job_id, run_id, attempt, head, name, "completed", conclusion), f"{name} attempt-{attempt} job differs")
    steps = {step["name"]: step for step in job["steps"]}
    need(all(step in steps and steps[step]["status"] == "completed" and steps[step]["conclusion"] == "success"
             for step in REQUIRED[name]), f"{name} required steps differ")


def metadata(c, pr, commit, run1, run2, jobs1, jobs2, artifact):
    need(pr["number"] == 257 and pr["head"]["sha"] == HEAD and pr["head"]["ref"] == BRANCH
         and pr["base"]["sha"] == BASE and pr["base"]["ref"] == "main"
         and pr["head"]["repo"]["full_name"] == pr["base"]["repo"]["full_name"] == REPO,
         "PR source differs")
    need(commit["sha"] == c["checkout"] and commit["tree"]["sha"] == TREE
         and [parent["sha"] for parent in commit["parents"]] == [BASE, HEAD], "synthetic checkout differs")
    for run, attempt in ((run1, 1), (run2, 2)):
        need((run["id"], run["run_attempt"], run["head_sha"], run["event"], run["head_branch"], run["path"])
             == (c["run_id"], attempt, HEAD, "pull_request", BRANCH, ".github/workflows/ci.yml"), "workflow lineage differs")
        need([(p["number"], p["head"]["sha"], p["base"]["sha"]) for p in run["pull_requests"]] == [(257, HEAD, BASE)], "PR run linkage differs")
    need(run1["status"] == "completed" and run1["conclusion"] == "failure", "attempt 1 is not the recorded failed candidate")
    need(run2["status"] == "completed" and run2["conclusion"] == "success", "attempt 2 is not green")
    by1 = {job["name"]: job for job in jobs1["jobs"]}
    by2 = {job["name"]: job for job in jobs2["jobs"]}
    need(len(by1) == 2 and set(by1) == set(REQUIRED), "attempt 1 job inventory differs")
    need("build-and-behavior" in by1 and by1["build-and-behavior"]["id"] == c["attempt1_build_job_id"], "attempt 1 build receipt differs")
    check_job(by1["build-and-behavior"], c["run_id"], c["attempt1_build_job_id"], 1, HEAD, "build-and-behavior", "success")
    need("browser-e2e" in by1 and by1["browser-e2e"]["id"] == c["attempt1_browser_job_id"], "attempt 1 Browser failure receipt differs")
    need((by1["browser-e2e"]["run_attempt"], by1["browser-e2e"]["head_sha"], by1["browser-e2e"]["status"], by1["browser-e2e"]["conclusion"])
         == (1, HEAD, "completed", "failure"), "attempt 1 Browser was not failed")
    need(len(by2) == 2 and set(by2) == set(REQUIRED), "attempt 2 job inventory differs")
    check_job(by2["build-and-behavior"], c["run_id"], c["attempt2_build_job_id"], 2, HEAD, "build-and-behavior", "success")
    check_job(by2["browser-e2e"], c["run_id"], c["attempt2_browser_job_id"], 2, HEAD, "browser-e2e", "success")
    need(artifact["name"] == "surface-e2e-artifacts" and not artifact["expired"]
         and artifact["workflow_run"]["id"] == c["run_id"] and artifact["workflow_run"]["head_sha"] == HEAD
         and re.fullmatch(r"sha256:[0-9a-f]{64}", artifact["digest"]) and artifact["size_in_bytes"] > 0,
         "attempt-2 artifact receipt differs")
    browser = by2["browser-e2e"]
    created = datetime.fromisoformat(artifact["created_at"])
    need(datetime.fromisoformat(browser["started_at"]) <= created <= datetime.fromisoformat(browser["completed_at"]),
         "artifact timestamp does not match attempt-2 Browser job")


def check_attempt1_failure(browser_log):
    need("[M287] automatic activation, measured motion, Reduce Motion and press paint" in browser_log
         and "case material ... FAILED after 1280.1s: motion presents an in-between frame" in browser_log
         and "e2e result: 7 passed; 1 failed; 20956 checks" in browser_log,
         "attempt-1 M287 diagnostic does not match the preserved failure")


def candidate():
    return runpy.run_path(str(ROOT / "hosted.py"))


def collect(c, output, config_path, config_sha):
    output = output.resolve()
    need(output.is_relative_to(Path("/tmp").resolve()) and not output.exists(), "use a new /tmp output")
    pr = gh(f"pulls/{c['pr_number']}")
    commit = gh(f"git/commits/{c['checkout']}")
    run1 = gh(f"actions/runs/{c['run_id']}/attempts/1")
    run2 = gh(f"actions/runs/{c['run_id']}/attempts/2")
    jobs1 = gh(f"actions/runs/{c['run_id']}/attempts/1/jobs?per_page=100")
    jobs2 = gh(f"actions/runs/{c['run_id']}/attempts/2/jobs?per_page=100")
    artifacts = gh(f"actions/runs/{c['run_id']}/artifacts?per_page=100")["artifacts"]
    candidates = [item for item in artifacts if item["name"] == "surface-e2e-artifacts" and not item["expired"]]
    need(candidates, "no unexpired Surface E2E artifact is listed for the exact run")
    log_tmp = output.parent / f".{output.name}.attempt2-browser.log"
    get(f"actions/jobs/{c['attempt2_browser_job_id']}/logs", log_tmp)
    early_browser_log = log_tmp.read_text()
    log_tmp.unlink()
    artifact_ids = re.findall(r"Artifact surface-e2e-artifacts(?:\.zip)? successfully finalized\. Artifact ID (\d+)", early_browser_log)
    need(len(artifact_ids) == 1, "attempt-2 Browser log must name one uploaded artifact ID")
    matching = [item for item in candidates if item["id"] == int(artifact_ids[0])]
    need(len(matching) == 1, "attempt-2 Browser artifact ID does not match the artifact listing")
    artifact = matching[0]
    metadata(c, pr, commit, run1, run2, jobs1, jobs2, artifact)
    output.mkdir(mode=0o700)
    shutil.copyfile(config_path, output / "config.json")
    for name, value in (("pr", pr), ("checkout", commit), ("run-attempt1", run1), ("run-attempt2", run2),
                        ("jobs-attempt1", jobs1), ("jobs-attempt2", jobs2), ("artifact-attempt2", artifact)):
        write(output / f"{name}.json", value)
    get(f"actions/jobs/{c['attempt1_build_job_id']}/logs", output / "build-attempt1.log")
    get(f"actions/jobs/{c['attempt1_browser_job_id']}/logs", output / "browser-attempt1.log")
    get(f"actions/jobs/{c['attempt2_build_job_id']}/logs", output / "build-attempt2.log")
    get(f"actions/jobs/{c['attempt2_browser_job_id']}/logs", output / "browser-attempt2.log")
    check_attempt1_failure((output / "browser-attempt1.log").read_text())
    helpers = candidate()
    build_text = (output / "build-attempt2.log").read_text()
    browser_text = (output / "browser-attempt2.log").read_text()
    need(re.findall(r"Artifact surface-e2e-artifacts(?:\.zip)? successfully finalized\. Artifact ID (\d+)", browser_text)
         == [str(artifact["id"])], "attempt-2 uploaded artifact ID differs from the artifact receipt")
    need(re.findall(r"SHA256 digest of uploaded artifact zip is ([0-9a-f]{64})", browser_text)
         == [artifact["digest"][7:]], "attempt-2 uploaded ZIP digest differs from the artifact receipt")
    need(re.findall(r"Artifact surface-e2e-artifacts has been successfully uploaded! Final size is (\d+) bytes", browser_text)
         == [str(artifact["size_in_bytes"])], "attempt-2 uploaded ZIP size differs from the artifact receipt")
    logs = helpers["check_logs"](c | {"checkout": c["checkout"]}, build_text, browser_text)
    selected = output / "selected"
    selected.mkdir()
    with tempfile.TemporaryDirectory(prefix="surface-q81-attempt2-zip-", dir="/tmp") as temporary:
        archive = Path(temporary) / "original.zip"
        get(f"actions/artifacts/{artifact['id']}/zip", archive)
        need(sha(archive) == artifact["digest"][7:] and archive.stat().st_size == artifact["size_in_bytes"],
             "attempt-2 original artifact ZIP digest or size differs")
        with ZipFile(archive) as bundle:
            members = {}
            for entry in bundle.infolist():
                path = PurePosixPath(entry.filename)
                if path.name in helpers["SELECTED"]:
                    need(not path.is_absolute() and ".." not in path.parts and path.name not in members
                         and not entry.is_dir() and 0 < entry.file_size < 20_000_000, "unsafe or duplicate selected artifact")
                    members[path.name] = entry
            need(set(members) == set(helpers["SELECTED"]), "attempt-2 selected artifact inventory differs")
            for name, entry in members.items():
                (selected / name).write_bytes(bundle.read(entry))
    choice = helpers["verify_choice_images"](selected, logs)
    forced = helpers["verify_forced_menu"](selected)
    divider = helpers["verify_divider"](selected, logs)
    typography = helpers["verify_typography"](selected, logs)
    badges = helpers["verify_badges"](selected, logs)
    receipt = {"scope": "attempt-1 failure and attempt-2 passing original artifact independently pinned; ZIP omitted",
               "artifact_digest": artifact["digest"], "config_sha256": config_sha, "logs": logs,
               "choice_menu": choice, "forced_choice": forced, "divider_composition": divider,
               "typography": typography, "navigation_badges": badges}
    write(output / "verified.json", receipt)
    (output / "README.md").write_text("# q81 attempt-2 hosted CI evidence\n\nThis package binds the passing build and Browser retry to the same frozen q81 PR checkout. It also retains attempt 1's successful build, failed Browser log, and exact M287 failure record. It keeps the attempt-2 artifact receipt, selected reports, and original images after verifying the original ZIP digest.\n\nRun `python3 -B hosted-retry.py --verify PACKAGE --config-sha CONFIG_SHA --manifest-sha MANIFEST_SHA` for offline readback.\n")
    shutil.copyfile(Path(__file__), output / "hosted-retry.py")
    for name in ("hosted.py", "browser-q78.py", "browser-q79.py", "browser-q80.py", "browser-q81.py", "evidence_common.py"):
        shutil.copyfile(ROOT / name, output / name)
    manifest = output / "SHA256SUMS"
    manifest.write_text("".join(f"{sha(path)}  {path.relative_to(output).as_posix()}\n"
                                for path in sorted(output.rglob("*")) if path.is_file() and path != manifest))
    return {"package": str(output), "manifest_sha256": sha(manifest), "artifact_digest": artifact["digest"]}


def verify(package, manifest_sha, config_sha):
    need(sha(package / "SHA256SUMS") == manifest_sha, "package manifest SHA differs")
    entries = {}
    for line in (package / "SHA256SUMS").read_text().splitlines():
        digest, name = line.split("  ", 1)
        path = PurePosixPath(name)
        need(re.fullmatch(r"[0-9a-f]{64}", digest) and not path.is_absolute() and ".." not in path.parts and name not in entries,
             "invalid evidence package manifest entry")
        entries[name] = digest
    actual = {path.relative_to(package).as_posix() for path in package.rglob("*") if path.is_file() and path != package / "SHA256SUMS"}
    need(actual == set(entries) and all(not (package / name).is_symlink() and sha(package / name) == digest for name, digest in entries.items()),
         "package inventory or file hash differs")
    c = config(package / "config.json", config_sha)
    metadata(c, read(package / "pr.json"), read(package / "checkout.json"), read(package / "run-attempt1.json"),
             read(package / "run-attempt2.json"), read(package / "jobs-attempt1.json"), read(package / "jobs-attempt2.json"),
             read(package / "artifact-attempt2.json"))
    helpers = candidate()
    check_attempt1_failure((package / "browser-attempt1.log").read_text())
    logs = helpers["check_logs"](c, (package / "build-attempt2.log").read_text(), (package / "browser-attempt2.log").read_text())
    need({path.name for path in (package / "selected").iterdir()} == set(helpers["SELECTED"]), "selected file inventory differs")
    result = {"scope": "attempt-1 failure and attempt-2 passing original artifact independently pinned; ZIP omitted",
              "artifact_digest": read(package / "artifact-attempt2.json")["digest"], "config_sha256": config_sha,
              "logs": logs, "choice_menu": helpers["verify_choice_images"](package / "selected", logs),
              "forced_choice": helpers["verify_forced_menu"](package / "selected"),
              "divider_composition": helpers["verify_divider"](package / "selected", logs),
              "typography": helpers["verify_typography"](package / "selected", logs),
              "navigation_badges": helpers["verify_badges"](package / "selected", logs)}
    need(read(package / "verified.json") == result, "saved verified receipt differs")
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--collect", type=Path)
    group.add_argument("--verify", type=Path)
    parser.add_argument("--config", type=Path)
    parser.add_argument("--config-sha", required=True)
    parser.add_argument("--manifest-sha")
    args = parser.parse_args()
    if args.collect:
        need(args.config is not None, "collection requires the exact reviewed config")
        result = collect(config(args.config, args.config_sha), args.collect, args.config, args.config_sha)
    else:
        need(args.manifest_sha is not None, "offline verification requires the package manifest SHA")
        result = verify(args.verify.resolve(), args.manifest_sha, args.config_sha)
    print(json.dumps(result, indent=2, ensure_ascii=False))
