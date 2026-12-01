#!/usr/bin/env python3
"""Update the Cards row after the exact candidate archive is verified."""

import argparse
import json
from pathlib import Path
import re
import subprocess


SOURCE = Path("/tmp/surface-md3-recovery/cards-v01101-on-tabs-actual-main")
HEAD = "875db56a767a8671150f932ae738d5aff75a027e"
TREE = "5851385615c4dd928da32e88dbb755b65b1e5dbc"
PATH = "docs/material-coverage.json"


def git(*args):
    return subprocess.check_output(["git", "-C", SOURCE, *args], text=True).strip()


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("receipt", type=Path)
    args = parser.parse_args()
    proof = json.loads(args.receipt.read_text())
    require(git("rev-parse", "HEAD") == HEAD and git("rev-parse", "HEAD^{tree}") == TREE
            and not git("status", "--porcelain"), "exact product checkout changed")
    require((proof["source"], proof["tree"]) == (HEAD, TREE), "wrong tested candidate")
    require(proof["native"]["passed"] and proof["native"]["three_transport_parity"]
            and proof["native"]["timed_ripple_readback"] and proof["native"]["visible_windows"] == 0,
            "missing native proof")
    require(proof["browser"]["passed"] and proof["browser"]["material_steps"] == 427
            and proof["browser"]["independent_readback"] and proof["browser"]["visible_windows"] == 0,
            "missing browser proof")
    require(proof["checks"]["full_workspace_passed"] and proof["checks"]["separate_metal_passes"] >= 21,
            "missing workspace and adapter checks")
    require(proof["archive"]["all_remote_blobs_match"], "unverified GitHub archive")
    link = proof["archive"]["url"]
    require(re.fullmatch(r"https://github\.com/faberline/surface/tree/[0-9a-f]{40}/docs/evidence/md3/cards-v01101-[a-z0-9-]+", link),
            "expected an immutable Cards archive URL")
    path = SOURCE / PATH
    existing = json.loads(path.read_text())
    variants = existing["families"]
    row = next(row for row in variants if row["id"] == "cards")
    require(row["status"] == "partial", "Cards already has a completion record")
    row.update({
        "status": "complete",
        "implemented": (
            "Elevated, Filled and Outlined use Material shape, color and elevation. Cards support "
            "structured slots, a single action or controlled checked state, and separate actions in a "
            "named group. The Gallery demonstrates captured drag reorder and the equivalent Move button. "
            "Pointer feedback starts at the accepted position and stays inside the rounded artwork. "
            "Reduce Motion uses a static pressed layer. Physical device touch and spoken screen-reader "
            "output did not run in this release's headless verification."
        ),
        "desktop_evidence": (
            "Actual headless Metal covers light and dark, 320 dp RTL at 200% text, the three appearances, "
            "focus and disabled behavior, and clipping of structured artwork. Two profile replays "
            "agree through Page.screenshot, CLI and MCP. A separate timed runtime checks the ripple's "
            f"origin, extent and reduced motion. Tested source {HEAD}. {link}"
        ),
        "web_evidence": (
            "Chrome WebGPU M78–M82 checks variant paint, keyboard and pointer input, controlled and "
            "disabled actions, assistive technology roles, touch reorder with rollback, and adaptive "
            "layout. M423/M453 verify ripple and reduced motion. M439/M440 verify artwork clipping and "
            f"feedback. The exact run passed 427 ordered Material steps and {proof['browser']['checks']:,} checks. {link}"
        ),
        "unit_evidence": (
            "The workspace tests cover Card tokens, adaptive layout, enabled and disabled activation, "
            "focus, accepted-origin feedback and reduced motion. The actual offscreen renderer separately "
            f"passed {proof['checks']['separate_metal_passes']} Metal tests. {link}"
        ),
    })
    path.write_text(json.dumps(existing, ensure_ascii=False, indent=2) + "\n")
    require(git("diff", "--name-only") == PATH, "qualification changed paths outside the coverage file")
    print(json.dumps({"family": "cards", "source": HEAD, "archive": link}))


if __name__ == "__main__":
    main()
