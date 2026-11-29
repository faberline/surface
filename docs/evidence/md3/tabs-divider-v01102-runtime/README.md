# Material 3 Tabs divider evidence

Surface commit `a53332e0bd324b787adebb672d28d0f1ee935e86`, tree `a9298be877589f960993dfcb9e2db51f16592cd9`,
uses Outline variant for Primary and Secondary tab dividers. Independent PNG
readback checks both exact paints in light and dark. The light palette has
distinct Outline and Surface variants; the dark palette may use the same color.
The stock Browser passed 417 ordered Material steps and
35,264 checks. The native and Browser receipts, original PNGs,
and window observations are in the portable record.

Read back with Python 3.12 and Pillow:

```sh
python3 -E -B portable/divider-evidence.py verify --out portable --seal 9cc6fd6c3a273704b24b40603d388dca41a5f29c1b8c8769547480d61d91e71b
```

The screenshots show headless output. They do not prove spoken VoiceOver,
physical touch input, or actual system accessibility preferences.
