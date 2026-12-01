import json
from pathlib import Path
import sys

from verify_progress_circular_colors import verify_progress_circular_colors
from verify_progress_custom import verify_progress_custom
from verify_progress_thickness import verify_progress_thickness

root = Path(sys.argv[1]).resolve(strict=True)
circular = verify_progress_circular_colors(root)
browser = circular["browser"]
result = {
    "status": "PASS",
    "browser": browser,
    "circular": circular,
    "linear": verify_progress_custom(root, browser),
    "thickness": verify_progress_thickness(root, browser),
}
print(json.dumps(result, indent=2))
