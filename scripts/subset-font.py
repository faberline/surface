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
MEDIUM_SOURCE = ASSETS / "NotoSansCJKtc-Medium.otf"
BOLD_SOURCE = ASSETS / "NotoSansCJKtc-Bold.otf"
EXTRA = ASSETS / "subset-extra.txt"
OUTPUT = ASSETS / "NotoSansCJKtc-Subset.otf"
MEDIUM_OUTPUT = ASSETS / "NotoSansCJKtc-Medium-Subset.otf"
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
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--medium", action="store_true", help="subset the pinned Medium face")
    group.add_argument(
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
    if args.medium:
        source, default_output = MEDIUM_SOURCE, MEDIUM_OUTPUT
    elif args.bold:
        source, default_output = BOLD_SOURCE, BOLD_OUTPUT
    else:
        source, default_output = SOURCE, OUTPUT
    output = args.output or default_output

    chars = big5_common()
    chars |= {chr(code) for code in range(0x20, 0x7F)}
    chars |= set(EXTRA.read_text(encoding="utf-8").strip())
    options = [
        str(source),
        "--text=" + "".join(sorted(chars)),
        "--layout-features=*",
        f"--output-file={output}",
    ]
    if args.medium:
        options.append("--name-IDs=1,2,3,4,5,6,16,17")
    subset.main(options)
    print(
        f"fontTools {fontTools.__version__}: "
        f"{len(chars)} characters, {output.stat().st_size} bytes"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
