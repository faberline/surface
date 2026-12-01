# Medium typography first GitHub Actions attempts

The candidate head is `e8c33b93c3449e51d8c1722faac7e0b65a47d0cc`.
The pull request checkout is `431157ead141d57c590ee1d866f3b8d414e1f833`.
Its tree matches the candidate tree
`d8e1592e911852a11a19fe0987132aec7b4b557d`.

- The original pull request run passed 420 Material steps and 36,211
  checks. This directory holds its original Actions logs, ZIP and
  independent readback. [PR attempt 1](https://github.com/faberline/surface/actions/runs/46540388589/attempts/1)
- GitHub marked the original push browser job as a failure after its
  hosted runner lost communication. The upload step did not run and
  GitHub listed zero artifacts. The original check annotation, job and
  run metadata are preserved in `push-attempt-1`. Its workflow log download
  returned BlobNotFound. [Push attempt 1](https://github.com/faberline/surface/actions/runs/46540364171/attempts/1)
- GitHub started a scoped retry of the failed browser job on the same
  head. The hosted runner for this attempt also lost communication. The
  Browser log download returned HTTP 404 and no artifact was uploaded.
  Its own metadata is saved in `push-attempt-2`. [Push attempt 2](https://github.com/faberline/surface/actions/runs/46540364171/attempts/2)

The saved PR collector corrects the expected Snackbar report filename.
The source bytes and original GitHub Actions artifact are unchanged.

Run these commands from this directory to check the saved bytes.

```sh
shasum -a 256 -c SHA256SUMS
(cd pull-request-attempt-1 && shasum -a 256 -c SHA256SUMS)
(cd push-attempt-1 && shasum -a 256 -c SHA256SUMS)
(cd push-attempt-2 && shasum -a 256 -c SHA256SUMS)
```
