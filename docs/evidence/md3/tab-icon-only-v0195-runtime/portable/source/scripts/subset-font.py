#!/usr/bin/env python3
"""Make the browser subset of Noto Sans CJK TC.

The default command makes the existing Regular subset. Pass `--bold` to make
the Bold subset from the pinned Bold source. Both keep printable ASCII, the
Big5 symbol block, and every character in subset-extra.txt. `--output` writes
the selected subset to a separate path without changing the default output.
The established Regular subset was generated with fontTools 4.68.0. The
reproducible Bold subset is generated with fontTools 4.66.1.
"""
import argparse
from pathlib import Path
import sys

import fontTools
from fontTools import subset

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "crates/surface-wgpu/assets"
SOURCE = ASSETS / "NotoSansCJKtc-Regular.otf"
BOLD_SOURCE = ASSETS / "NotoSansCJKtc-Bold.otf"
EXTRA = ASSETS / "subset-extra.txt"
OUTPUT = ASSETS / "NotoSansCJKtc-Subset.otf"
BOLD_OUTPUT = ASSETS / "NotoSansCJKtc-Bold-Subset.otf"


def big5_common():
    chars = set()
    for lead in range(0xA1, 0xC7):
        for tail in list(range(0x40, 0x7F)) + list(range(0xA1, 0xFF)):
            try:
                chars.add(bytes([lead, tail]).decode("big5"))
            except UnicodeDecodeError:
                pass
    return chars


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--bold",
        action="store_true",
        help="subset NotoSansCJKtc-Bold.otf instead of the default Regular font",
    )
    parser.add_argument(
        "--output",
        type=Path,
        help="write to this path instead of the selected default asset path",
    )
    args = parser.parse_args()
    source = BOLD_SOURCE if args.bold else SOURCE
    output = args.output or (BOLD_OUTPUT if args.bold else OUTPUT)

    chars = big5_common()
    chars |= {chr(code) for code in range(0x20, 0x7F)}
    chars |= set(EXTRA.read_text(encoding="utf-8").strip())
    subset.main([
        str(source),
        "--text=" + "".join(sorted(chars)),
        "--layout-features=*",
        f"--output-file={output}",
    ])
    print(
        f"fontTools {fontTools.__version__}: "
        f"{len(chars)} characters, {output.stat().st_size} bytes"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
