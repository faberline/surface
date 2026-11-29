# Material 3 Radio button verification for v0.1.84

The candidate for PR #261 is `d24f4513875bcd4d90c64b18e2f0ffd6763edf5b`. Its tree is `c0561a2c520ffaeafe04ea7c9bdabcc3613e8712`.
The parent is `6b457797089cc5092d23ebde2709028e436b9317`, the merge of PR #259.

Headless Chrome ran 390 Material steps and 32,861 checks.
The focused Chrome run tests the four Radio behaviors and Forced Colors.
Headless Metal reproduced 12 PNG captures through Page.screenshot, CLI and MCP.
Native contrast uses the Gallery preview. Chrome tests actual Forced Colors emulation.

Read back with Python 3.12, Git and Pillow.

```sh
python3 -E -B local/radio-evidence.py verify --out local --seal ee966709baeb71e42cf2c41d7af10179995dbc6795c863617032279f7f32ef42
python3 -E -B push/hosted.py --verify push --config-sha e0dd1cefb660cf3c8fc5f75d9d5a5c76d803ef3dd462398ed1e5058270bd0747 --manifest-sha 8fc24400ad40f2e77495dae0cd403f152ab1540e30d686866b9ad8a3c206b752
python3 -E -B pull_request/hosted.py --verify pull_request --config-sha 4c07fcaee89adf2f05c91886d921f8815e465945d4c879ea5689dd0922483382 --manifest-sha aad8556cc9ad0fc4ad1528e8c0792970c11d489cb16fef658eaed7336ccf664b
```

[Original push workflow](https://github.com/faberline/surface/actions/runs/46217096201)
[Original pull request workflow](https://github.com/faberline/surface/actions/runs/46217102237)
