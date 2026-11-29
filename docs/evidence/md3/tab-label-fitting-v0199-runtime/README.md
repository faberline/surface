# Material 3 Tab label fitting runtime evidence

Surface commit `04503d5a7a2ff4e7fb23ad50f5ae079c08db37ba`, tree `52661e9c676066aebfa6bba29fdab1083c4427ce`,
uses real text measurement to select fixed or scrollable tabs and reports labels
that need more room. The stock Browser passed 415 ordered
Material steps and 35,202 checks. The native and Browser receipts,
original screenshots, and window observations are in the portable record.

Read back with Python 3.12 and Pillow:

```sh
python3 -E -B portable/readback.py --root portable --seal 022eda59d9ead8ef4585f44d598ec01a1218f3af27782eb6780ebe915570dfe8
```

Tabs remain partial: divider color and offscreen Web accessibility require work.
