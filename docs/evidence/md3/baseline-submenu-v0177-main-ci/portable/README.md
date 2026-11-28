# Surface q77 first-main-run evidence

This read-only collector packages the first successful `main` push run after PR #253 merges. It pins the exact merge commit, parent, source tree, run and job IDs. It keeps the original build and browser logs, four typed menu reports and eleven original PNGs. It checks M1–M379 in order, except M23, and reads pixels from both original submenu screenshots.

After the controller supplies the exact first-main-run config, collect with `python3 -B hosted-main.py --collect /tmp/NEW-PACKAGE --config /tmp/CONFIG.json --config-sha CONFIG_SHA`.

Repeat offline checks with `python3 -B hosted-main.py --verify PACKAGE --config-sha CONFIG_SHA --manifest-sha MANIFEST_SHA`.
