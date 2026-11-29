# Detached AppKit Switch probe

The probe compares the adapter's switch with AppKit NSSwitch. It checks the
role, subrole, numeric state and enabled accessibility press. It leaves the
view detached. The guard watches for an owned window and for the test exit.

The vendor copy matches the accepted Switch AppKit source from the Surface
runtime evidence at commit 0e3f248f1218c547a240d3741d53c2c7a3aef9ef. The
runner compares the vendor directory with the exact clean candidate. Compile
and run this probe only after the combined Switch source is pinned.

    sh guarded-appkit.sh <source> <commit> <tree>

Keep the original receipt with the headless Gallery and WebGPU results.
