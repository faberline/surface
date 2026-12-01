# Provisional q101 Native Tabs witness

This toolkit is pinned to the q101 pre-reanchor source. It is provisional until
q100 is released and q101 is reanchored on actual main. It checks native focus,
manual selection, disabled skip, named tab lists and panel links. It does not
prove Web accessibility projection or spoken screen-reader output.

When the exact stock build is complete, bind its inputs:

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-recovery/q101-native-witness/create-config.py --bind-build --build /tmp/surface-md3-recovery/q101-on-q100-pr287-runtime/build --out /tmp/surface-md3-recovery/q101-native-witness/config.json
```

After controller GPU clearance, use the printed config SHA:

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-recovery/q101-native-witness/tabs_native.py run --config /tmp/surface-md3-recovery/q101-native-witness/config.json --config-sha256 CONFIG_SHA256 --out /tmp/surface-md3-recovery/q101-native-witness/run-01
```

Replace `run` with `verify` to read the sealed packet without an app. Each of
960×800 wide light and 320×960 compact dark RTL at 200% runs twice. The tool
checks Page, CLI and MCP PNG bytes and continuously monitors for windows. The
first actual run must validate its profile and rendering assumptions. Preserve
failures. `selfcheck.py` uses synthetic data only.
