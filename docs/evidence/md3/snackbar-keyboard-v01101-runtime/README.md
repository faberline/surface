# Material 3 Snackbar keyboard and feedback evidence

Surface commit `1d9632f01d74ce4cf4211d9e6611901a27f3cae0`, tree `ed4020c8157906ecf45ad90bf27a429648bf80ba`,
covers the Snackbar Escape route, focus return and persistent feedback. The focused Chrome run checked Alt+G and the two Escape paths. The stock Browser passed 417 ordered
Material steps and 35,253 checks. The native and Browser receipts,
original screenshots, and window observations are in the portable record.

Read back with Python 3.12 and Pillow:

```sh
python3 -E -B portable/snackbar-evidence.py verify --out portable --seal 9c92caf14c1f1f0f54b5bec690eeb98d4007f6620a9eaa3be03a37bcfe7295ea
```

The native replay uses Surface keyboard actions and real elapsed time. Chrome uses a controlled clock for the passive expiry. The screenshots show the headless output.
