# Tabs original PR R2 Browser failure

Run 46577586128 is the original pull request attempt for submitted commit 672c0c54dd4e001ed28072a0df7541bfb079da88. Browser job 142403842601 failed at M422. It timed out after 30 seconds while waiting for a 960 by 800 viewport. The build-and-behavior job 142403842911 passed.

The artifact ZIP passed its SHA-256, size, and ZIP integrity checks. It has 1,101 members. It contains no M422 report or PNG. The M421 JSON report and light and dark PNGs are retained under prior-step. Their bytes match the prior archive.

This R2 failure is a viewport setup timeout. It is separate from R1, which failed while focusing Overview before contrast captures. It is also separate from runner losses.

The original run, job responses, annotations, logs, artifact metadata, retrieval receipt, and original SHA256SUMS remain in this packet. The ZIP is not copied. Its ID, digest, and size are in artifacts.json and failure-receipt.json.
