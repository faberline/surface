from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys

kit=Path(__file__).resolve().parent
source=kit.parent/"carousel-v01104-after-progress"
build=kit/"build"
manifest=kit/"source.sha256"
stock=build/"stock.sha256"
binaries=build/"native/SHA256SUMS"
artwork=kit/"native-artwork"
pagination=kit/"native-pagination"
browser=kit/"browser-reader"

def sha(file):
    return sha256(file.read_bytes()).hexdigest()

commit,tree,parent=subprocess.check_output(
    ["git","-C",str(source),"rev-parse","HEAD","HEAD^{tree}","HEAD^"],text=True,
).splitlines()
assert (commit,tree,parent)==(
 "469065889f163f31c9b13e47c7c076e94f270ee7","b52e72c31dd0641d0a01f13b081bafcffc2000ba",
 "69dc2136f911e49ffbee23f239c3f995a192a19d",
)
source_seal=sha(manifest)
assert build.joinpath("BUILD-COMPLETE").read_text().splitlines()==[tree,source_seal]
assert sha(kit.parent/"carousel-v01104-plan/source-r2.sha256")==source_seal
runner=build/"stock/debug/surface-e2e"
rows=(source/"e2e/src/material.rs").read_text().split("pub const STEPS: &[&str] = &[",1)[1].split("];",1)[0]
steps=re.findall(r'"(M[0-9]+)"',rows)
assert len(steps)==len(set(steps))==441
assert steps[-6:]==["M431","M432","M435","M436","M437","M438"]
assert not {"M433","M434"}.intersection(steps)
common=["--source",source,"--source-commit",commit,"--source-tree",tree,
        "--source-files",str(len(manifest.read_text().splitlines()))]
art_cfg=artwork/"config.json"
pages_cfg=pagination/"config.json"
browser_cfg=browser/"full-config.json"
assert not any(p.exists() for p in (art_cfg,pages_cfg,browser_cfg))
subprocess.run([
 sys.executable,"-E","-B",artwork/"create-config-q110.py",*common,
 "--source-parent",parent,"--source-manifest",manifest,"--source-manifest-sha256",source_seal,
 "--build",build,"--build-complete-sha256",sha(build/"BUILD-COMPLETE"),
 "--stock-manifest-sha256",sha(stock),"--native-manifest-sha256",sha(binaries),"--out",art_cfg,
],check=True)
subprocess.run([
 sys.executable,"-E","-B",pagination/"create-config.py",*common,
 "--binary-manifest",binaries,"--binary-sha256",sha(binaries),"--out",pages_cfg,
],check=True)
art_reader=artwork/"verify_q110_capture.py"
text=art_reader.read_text()
for old,new in {
 "/tmp/surface-md3-recovery/q110-carousel-rounded-artwork-r2-runtime/native/run-08":str(artwork/"run-01"),
 "fbbbc7133c52933fe85f9bdc08a7aa206da4b9a1":commit,
 "875392043572ece5eff4b20650fcc0556573f9d2":tree,
 "ce1ed55e526c07567445e9d00029b5fba9b8ecfb":parent,
 "b3a5d2350dfaec680d058107c324ad476dd75a7fc4a8962c7241b3035599ae4e":source_seal,
 "b270d267a12f77fad329f41e845ef21de6c36cd97628ba9dc76311c3d0624ace":sha(binaries),
}.items():
    assert old in text,old
    text=text.replace(old,new)
art_reader.write_text(text)
browser_cfg.write_text(json.dumps({
 "source":str(source),"source_commit":commit,"source_tree":tree,"runner":str(runner),
 "runner_sha256":sha(runner),"reader_sha256":sha(browser/"verify_pixels.py"),
 "source_manifest_sha256":source_seal,"stock_manifest_sha256":sha(stock),"steps":steps,
},indent=2)+"\n")
print(json.dumps({"artwork":sha(art_cfg),"pagination":sha(pages_cfg),"browser":sha(browser_cfg),"steps":len(steps)}))
