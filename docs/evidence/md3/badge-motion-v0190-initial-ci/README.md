# Initial Badge motion candidate checks

These archives preserve the original push and PR workflows for 7394bff906317ea827e4a245a520e335342c49e4.
They both checked source tree b7cabdec9ea915905c2975b646a0fb85aca51134 against 9824615e6e6e3078c4da944f95a46ca64e9a30bc and ran all eight suites.
The push and PR workflows passed 403 Material steps with 34068 and
34068 checks, respectively.

GitHub main advanced through #272 after these workflows started. Both runs
belong to the initial PR head. The updated PR head has separate source,
local runtime, and hosted verification records.

Use Python 3.12 and Pillow to verify the retained reports and screenshots.

    python3 -E -B push/hosted.py --verify push --config-sha dee55720b004931dbab881daac0dddadc38f64d203582649426a176f4d48106d --manifest-sha 879c92c87ad581acc194288b978a38da1d57d06d8619cbc90974cd91b66155a6
    python3 -E -B pr/hosted.py --verify pr --config-sha 411f475105fce9a07044c438d27f296c9536189b01d3dc178e632930c47b445a --manifest-sha 076b69a4309005f561ebc823af6309a114ce14c570bd096db287e0c4ac84007f

[Original push](https://github.com/faberline/surface/actions/runs/46282751681)
· [Original PR](https://github.com/faberline/surface/actions/runs/46282760369)
· [Initial local runtime](https://github.com/faberline/surface/tree/34a3879ff35a731a3796704c62a55dd10f0a16fb/docs/evidence/md3/badge-motion-v0190-runtime)
