# Tabs original push R2 Browser failure

Run 46577579483 is the original push attempt for commit 672c0c54dd4e001ed28072a0df7541bfb079da88. Browser job 142403820535 reached M421, then failed while waiting 30 seconds for a 960 by 800 viewport. The build-and-behavior job 142403820872 passed.

The artifact ZIP passed its SHA-256, size, and ZIP integrity checks. It has 1,098 members. Its last saved Tabs-related report is material-snackbar-keyboard-feedback.json, which records M419 and M420. The log shows M421 started, but the ZIP contains no M421 report, divider PNG, or other Tabs divider file. Thus M421 wrote no artifact files in this failed run.

This is a viewport setup timeout. The M419 and M420 report is retained under `prior-step`. The original run, job responses, annotations, logs, artifact metadata, retrieval receipt, and original SHA256SUMS remain in this packet. The artifact ID, digest, and ZIP size are in `artifacts.json` and `failure-receipt.json`.
