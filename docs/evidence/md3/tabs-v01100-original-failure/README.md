# Tabs original PR Browser failure

First PR attempt 46568982569 for submitted commit 204bb59e75158d9b93d4d27911b9861713624217 and tested merge 0cf09b8f937600c3904882d3a53a9aa50634f19d. The build-and-behavior job passed. Browser job 142375065662 reached M422 then timed out while trying to put focus on Overview. That action precedes the first contrast screenshot. Its artifact has no M422 contrast report or screenshots. The M421 divider evidence is retained here to distinguish the last preceding step.

The full original artifact ZIP was read and verified against its GitHub SHA-256 and size. Its digest and ID are in artifacts.json. The original logs, job responses and ZIP hash manifest remain in this packet. The result is a failed Browser test.

[Original run](https://github.com/faberline/surface/actions/runs/46568982569/attempts/1)
