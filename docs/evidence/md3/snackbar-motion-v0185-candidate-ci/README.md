# Surface v0.1.85 candidate checks

The original push and PR workflows cover candidate 42dc700f9471ba5b9e208901e004882ca20c2fff and tree
5576611b4683602aea281b6f68eb73c6f0bd91d4. Both passed 392 Material steps and all eight browser and bridge
suites. The Material suite passed 32918 checks in the push and
32918 checks in the PR workflow. Radio and Snackbar have separate
steps and separate original reports.

Each selected set retains the original logs and PNGs from the checked ZIP.
Use Python 3.12 and Pillow to read back the archives.

    python3 -E -B push/hosted.py --verify push --config-sha e74df1ef5cbcb14b86055466743d8aaf3ffe84b7e630f6c7d7b3f92a66f2dc10 --manifest-sha f7a3e97e4f149dff3673c76f0dcdb7075ae0e00352afab23dc3eb3a1d9852996
    python3 -E -B pr/hosted.py --verify pr --config-sha bf046ec97728114c84cb2d433ac25e0b435f4d867fc14adcc453a8d445755346 --manifest-sha d29317c95cee058ca831b77bedf444e7215f26e7a06bd1e59799ebb2ba468c4f

[Original push](https://github.com/faberline/surface/actions/runs/46224986398)
· [Original PR](https://github.com/faberline/surface/actions/runs/46224989220)
