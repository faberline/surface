"""Check q98 Snackbar receipts and original PNGs without starting Chrome."""
import hashlib, json, math, re
from collections import Counter
from pathlib import Path
from PIL import Image, ImageChops

NAMES=('material-snackbar-shortcut-action.png','material-snackbar-inline-before.png','material-snackbar-inline-after.png')
def need(ok,msg):
    if not ok: raise ValueError(msg)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def rect(v):
    need(isinstance(v,list) and len(v)==4 and all(type(x) in (int,float) and math.isfinite(x) for x in v) and v[2]>0 and v[3]>0,'invalid rectangle'); return v

def verify_keyboard_feedback(artifacts,browser=None):
    root=Path(artifacts); path=root/'material-snackbar-keyboard-feedback.json'; r=json.loads(path.read_text())
    need(re.fullmatch(r'Chrome/\d+(?:\.\d+){3}',r.get('browser','')) and (browser is None or r['browser']==browser),'Chrome identity differs')
    need(r['steps']==['M419','M420'] and r['errors']==[],'steps or errors differ')
    need(all(r[k] is True for k in ('outside_escape_kept_open','action_escape','close_escape')) and r['focus_restored']=='snackbar-show-undo','keyboard receipt differs')
    need(isinstance(r['first'],str) and r['first'] and isinstance(r['second'],str) and r['second'] and r['first']!=r['second'],'Snackbar identifiers differ')
    need(r['passive_message']==r['inline_after_expiry']=='變更已儲存','inline message differs')
    state=r['state']; need(state['visible'] is None and state['presented_id'] is None and state['dismissed']==2 and state['expired']==1 and state['acted']==0,'final Snackbar state differs')
    canvas=rect(r['canvas']); before=rect(r['inline_before_bounds']); after=rect(r['inline_after_bounds'])
    need(r['dpr']==2 and before==after and canvas[2]==960 and canvas[3]<=804 and 0<=before[0] and 0<=before[1] and before[0]+before[2]<=canvas[2] and before[1]+before[3]<=canvas[3],'inline bounds differ')
    x,y,w,h=before; box=tuple(math.floor(v*2+.5) for v in (canvas[0]+x,canvas[1]+y,canvas[0]+x+w,canvas[1]+y+h))
    crops=[]
    for name in NAMES:
        with Image.open(root/name) as im:
            need(im.format=='PNG' and im.mode in ('RGB','RGBA') and im.size==(1920,1608),'original PNG format or dimensions differ')
            if name!=NAMES[0]:
                need(0<=box[0]<box[2]<=im.width and 0<=box[1]<box[3]<=im.height,'inline crop outside screenshot')
                crops.append(im.convert('RGB').crop(box))
    before_image, after_image = crops

    # The Snackbar and this layout box overlap, but the inline message sits at
    # the leading edge. Read back the painted message from the frame after the
    # overlay closes, then compare its visible pixels in both original frames.
    background, count = Counter(after_image.get_flattened_data()).most_common(1)[0]
    need(count > after_image.width * after_image.height * 0.7,
         "the settled inline message lacks a uniform background")
    background_image = Image.new("RGB", after_image.size, background)
    glyphs = ImageChops.difference(after_image, background_image).getbbox()
    need(glyphs is not None, "the settled inline message has no painted glyphs")
    left, top, right, bottom = glyphs
    need(left < after_image.width / 8 and right < after_image.width / 2
         and right - left > 8 and bottom - top > 8,
         "the settled inline message does not fit its leading region")
    visible = (0, 0, right + 2 * r["dpr"], after_image.height)
    need(ImageChops.difference(before_image.crop(visible), after_image.crop(visible)).getbbox() is None,
         "the visible inline message changed or was obscured before expiry")
    return {
        "report_sha256": sha(path),
        "screenshots": {name: sha(root / name) for name in NAMES},
        "inline_layout_crop": list(box),
        "inline_glyph_crop": [box[0] + left, box[1] + top, box[0] + right, box[1] + bottom],
        "scope": "Offline receipt, original PNG dimensions and stable visible inline message pixels.",
    }
