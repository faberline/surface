#!/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
"""Print an independent JSON readback for the saved Card artwork captures."""
import json
from pathlib import Path
import sys

from verify_card_artwork import verify

if len(sys.argv) != 2:
    raise SystemExit("usage: verify_card_artwork_cli.py ARTIFACT_DIRECTORY")
result = verify(Path(sys.argv[1]).resolve(strict=True))
print(json.dumps(result, indent=2, ensure_ascii=False))

