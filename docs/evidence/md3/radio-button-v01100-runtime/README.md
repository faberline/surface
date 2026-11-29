# Material 3 Radio button runtime evidence

Surface commit `6dfc6c898b1badd9e9e278fa5a1e2d6f3a0f0c82`, tree `a70afa7c4d1564feec5d6f73ef51ee6c76b06abd`,
covers native and Web Radio behavior, accessibility metadata and paint. The stock Browser passed 415 ordered
Material steps and 35,202 checks. The native and Browser receipts,
original screenshots, and window observations are in the portable record.

Read back with Python 3.12 and Pillow:

```sh
python3 -E -B portable/radio-evidence.py verify --out portable --seal 522148d57bc81ff6a860a2e0388aa5febed2d55e81c390b57394b3400568be27
```

Native screen-reader speech, physical input and actual macOS high-contrast settings were not tested.
