from hashlib import sha256
import json
from pathlib import Path

from PIL import Image

root = Path(__file__).resolve().parent
raw = root / "run-01"
report = json.loads((raw / "report.json").read_text())
guard = json.loads((root / "guard-result.json").read_text())
assert "backend: Metal" in report["adapter"]
assert guard["status"] == 0 and guard["samples"] and not any(guard["samples"]) and not guard["errors"]
assert len(report["frames"]) == 8
phases = {}
for frame in report["frames"]:
    source = raw / frame["png"]
    with Image.open(source) as image:
        raster = image.convert("RGB")
    assert raster.size == (168, 72)
    masks = []
    for x, y, width, height in frame["bounds"]:
        assert width == height == 40 and x == int(x) and y == int(y)
        x, y = int(x), int(y)
        samples = list(raster.crop((x,y,x+40,y+40)).getdata())
        active = {index for index, pixel in enumerate(samples) if pixel == tuple(frame["active"])}
        track = {index for index, pixel in enumerate(samples) if pixel == tuple(frame["track"])}
        masks.append((active, track))
    assert len(masks[0][0]) > 15 and masks[0][0] == masks[1][0]
    assert not masks[0][1] and len(masks[1][1]) > 20
    phases[frame["theme"], frame["phase"]] = (
        masks,
        {"active_pixels":len(masks[0][0]), "explicit_track_pixels":len(masks[1][1]),
         "original_png_sha256":sha256(source.read_bytes()).hexdigest()}
    )
for theme in ("light","dark"):
    get = lambda phase: phases[theme,phase][0]
    assert get("normal-0") != get("normal-900")
    assert get("reduced-0") == get("reduced-900") == get("normal-0")
print(json.dumps({"status":"PASS","window_samples":len(guard["samples"]),
    "frames":{f"{t}-{phase}":value[1] for (t,phase),value in phases.items()}},indent=2))
