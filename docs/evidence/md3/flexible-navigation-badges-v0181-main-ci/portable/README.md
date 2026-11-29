# Surface v0.1.81 main push evidence

This collector is read-only. It accepts the exact merge commit and first
successful push run after PR #257 has merged onto the reviewed v0.1.80 base.
It checks the eight CI suites and the 385 ordered Material steps M1–M386,
except M23. It also checks the inherited menu, Divider and typography proof,
plus M385–M386 Flexible Navigation Badge semantics and original PNG pixels.

After merge, add a reviewed `config.json` with exactly these fields:
`pr_number`, `run_id`, `build_job_id`, `browser_job_id`, and `checkout`.
Then run `python3 -B hosted-main.py --collect /tmp/<new-package> --config
config.json --config-sha <sha256>`. The collector downloads only the original
CI records, logs and artifact data. It omits the ZIP after checking its GitHub
digest and size. Run `python3 -B hosted-main.py --verify <package>
--config-sha <sha256> --manifest-sha <sha256>` for offline readback.
