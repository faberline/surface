import json
from pathlib import Path
import sys

from verify_carousel_artwork import verify as artwork
from verify_carousel_emphasized import verify as emphasized
from verify_carousel_pagination import verify as pagination

root=Path(sys.argv[1]).resolve(strict=True)
reports={"artwork":artwork(root),"settle_motion":emphasized(root),"pagination":pagination(root)}
assert all(report["status"]=="PASS" for report in reports.values())
assert len({report["browser"] for report in reports.values()})==1
print(json.dumps({"status":"PASS",**reports},indent=2))
