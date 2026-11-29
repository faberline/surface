# q81 attempt-2 hosted CI evidence

This package binds the passing build and Browser retry to the same frozen q81 PR checkout. It also retains attempt 1's successful build, failed Browser log, and exact M287 failure record. It keeps the attempt-2 artifact receipt, selected reports, and original images after verifying the original ZIP digest.

Run `python3 -B hosted-retry.py --verify PACKAGE --config-sha CONFIG_SHA --manifest-sha MANIFEST_SHA` for offline readback.
