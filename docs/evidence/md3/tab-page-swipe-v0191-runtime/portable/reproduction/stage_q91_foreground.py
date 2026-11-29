#!/usr/bin/env python3
"""Stage q91 exact-source foreground evidence from one generator-pinned runtime kit. This does not build or launch."""
import argparse, hashlib, json, os, re, runpy, shutil, subprocess, sys, tempfile
from pathlib import Path

PREP=Path(__file__).resolve().parent
Q90=PREP/"inherited-q90-badge"
Q90_SEAL="3859590b15df61ec0e1c60c3d46c4d16504e4edd3840e1ce5757a6ab0c64b168"
R1_HISTORY=Path("/tmp/surface-md3-v0191-tab-page-swipe-proof-r2")
R1_MANIFEST_SHA="7547fdea64ec96c998376b9a9e39ae4152cc0fa2ee388ff9595c4841dd5a445e"
R1_FMT_SHA="40b439fa654c863535b280d29b848e91d53e6a6764dfbcc8a89c72d9db67b10c"
Q91_HEAD="a9531468ab65e0d95e2b8a8fbf75a91c32af7cf9"
Q91_PARENT="499dd3979b2bf0a715bc04a290c626f85a9634c0"
Q91_TREE="dea43b705fb118653a7341e104104cfc5536095f"
Q91_MANIFEST="6cc39307bd15269e1465cbdd09b4cd71dceb145478a278d0b26ca6c47886f258"
BUILD_SCRIPT_SHA="49631f2352013ed3193a080cc7b203f96321d29bcab955baecefa9501f3a8ac6"
Q90_TREE="152995458477230601b6cdd53b2f4751e284094a"
Q272_PARENT="4f4b2d354f173a4e902c99110b8edcd961bc2e3f"
HEX=re.compile(r"[0-9a-f]{64}\Z")
METAL_OFFSCREEN={
"gpu_offscreen_bottom_corners_are_not_swapped","gpu_offscreen_per_corner_shapes",
"gpu_offscreen_capture_reads_rgba_in_both_formats","gpu_offscreen_paints_clips_rounding_text_and_order",
"gpu_offscreen_motion_animates_color_and_corners","gpu_offscreen_scaled_text_keeps_both_clipped_lines",
"opacity_group::gpu_offscreen_opacity_groups_reject_invalid_ranges",
"isolated_transform::gpu_offscreen_transform_groups_scale_crop_round_and_composite_in_device_pixels",
"gpu_offscreen_raster_preserves_crop_clip_alpha_and_draw_order_in_both_formats",
"list_ripple::gpu_offscreen_list_ripple_keeps_photo_focus_and_clip_in_order",
"text_alignment::gpu_offscreen_text_alignment_uses_each_visual_line",
"isolated_transform::gpu_offscreen_transform_identity_matches_direct_and_opacity_and_rejects_invalid_groups",
"loading_indicator::gpu_offscreen_loading_indicator_paints_each_shape_and_reduced_motion",
"basic_dialog_motion::gpu_offscreen_basic_dialog_motion_blends_scrim_and_isolated_panel",
"full_screen_dialog_motion::gpu_offscreen_full_screen_fab_moves_and_clips_real_dialog_pixels",
"opacity_group::gpu_offscreen_opacity_groups_composite_once_and_preserve_draw_lanes",
"raster::tests::gpu_offscreen_raster_cache_reuses_shared_pixels_and_evicts_by_count_and_bytes",
"raster::tests::gpu_offscreen_raster_cache_custom_limits_keep_thumbnail_bindings_between_frames"}
METAL_SELECTION={"right_aligned_wrapped_selection_agrees_with_shaped_geometry",
"paired_selection_matches_single_draw_references_at_fractional_clip_edges"}

def need(ok,msg):
    if not ok: raise RuntimeError(msg)
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def data(p): return json.loads(Path(p).read_text())
def copy(src,dst):
    dst=Path(dst); dst.parent.mkdir(parents=True,exist_ok=True); shutil.copy2(src,dst)
def tree(src,dst): shutil.copytree(src,dst,symlinks=False)
def tools_seal(folder):
    files=sorted((p for p in folder.rglob("*") if p.is_file() and p.name!="TOOLS.sha256"),key=lambda p:p.relative_to(folder).as_posix())
    index=folder/"TOOLS.sha256"; index.write_text("".join(f"{sha(p)}  {p.relative_to(folder).as_posix()}\n" for p in files)); return sha(index)
def rows(path):
    d={}; names=[]
    for line in Path(path).read_text().splitlines():
        m=re.fullmatch(r"([0-9a-f]{64})  (.+)",line); need(m is not None,f"bad checksum row: {path}")
        h,n=m.groups(); q=Path(n); need(not q.is_absolute() and ".." not in q.parts and n not in d,"unsafe manifest row"); d[n]=h; names.append(n)
    need(names and names==sorted(names),f"empty/unsorted manifest: {path}"); return d
def verify_manifest(root,index,expected=None):
    root=Path(root).resolve(strict=True); index=Path(index).resolve(strict=True)
    if expected: need(sha(index)==expected,f"manifest seal differs: {index}")
    d=rows(index)
    for n,h in d.items():
        p=root/n; need(p.is_file() and not p.is_symlink() and p.resolve().is_relative_to(root) and sha(p)==h,f"manifest member differs: {n}")
    return d
def test_summary(path):
    txt=Path(path).read_text(errors="replace"); rec=re.findall(r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;",txt,re.M)
    need(rec and all(s=="ok" and f=="0" for s,p,f,i in rec),f"test log failed or has no summary: {path}")
    return {"summaries":len(rec),"passed":sum(int(x[1]) for x in rec),"failed":0,"ignored":sum(int(x[3]) for x in rec),"sha256":sha(path)}
def check_source(kit,pins):
    src=Path(pins["source"]).resolve(strict=True); index=Path(pins["source_manifest"]).resolve(strict=True); entries=verify_manifest(src,index,pins["source_manifest_sha256"])
    need((pins["head"],pins["parent"],pins["source_manifest_sha256"],pins["branch"])==(Q91_HEAD,Q91_PARENT,Q91_MANIFEST,"codex/md3-tab-page-swipe-v0191-foreground-candidate") and subprocess.check_output(["git","-C",str(src),"rev-parse","refs/heads/"+pins["branch"]],text=True).strip()==pins["head"],"source candidate ref differs from sealed head")
    need(pins["tree"]==Q91_TREE and pins["parent_tree"]==Q90_TREE and pins["parent_parent"]==Q272_PARENT,"generator q91 base/tree pins differ")
    need(type(pins["source_files"]) is int and len(entries)==pins["source_files"],"source file count differs")
    need(re.fullmatch(r"[0-9a-f]{40}",pins["head"]) and re.fullmatch(r"[0-9a-f]{40}",pins["parent"]),"generator did not provide actual full commit IDs")
    got=subprocess.check_output(["git","-C",str(src),"rev-parse","HEAD","HEAD^{tree}","HEAD^"],text=True).splitlines()
    need(got==[pins["head"],pins["tree"],pins["parent"]],"runtime source head/tree/parent differs from generated pins")
    need(subprocess.check_output(["git","-C",str(src),"show","-s","--format=%P",pins["head"]],text=True).strip()==pins["parent"],"q91 must have the verified squash as sole parent")
    need(subprocess.check_output(["git","-C",str(src),"rev-parse",pins["parent"]+"^{tree}"],text=True).strip()==pins["parent_tree"],"q90 squash parent tree differs")
    need(subprocess.check_output(["git","-C",str(src),"show","-s","--format=%P",pins["parent"]],text=True).strip()==pins["parent_parent"],"q90 squash parent-parent differs")
    status=subprocess.check_output(["git","-C",str(src),"--no-optional-locks","status","--porcelain","--untracked-files=all"],text=True); need(not status,"runtime source is dirty")
    tracked=subprocess.check_output(["git","-C",str(src),"ls-tree","-r","--name-only","HEAD"],text=True).splitlines()
    actual={p.relative_to(src).as_posix() for p in src.rglob("*") if (p.is_file() or p.is_symlink()) and ".git" not in p.relative_to(src).parts}
    need(set(tracked)==set(entries)==actual,"source manifest/tree/working inventory differs")
    need(re.search(r'^version = "0\.1\.91"$',(src/"Cargo.toml").read_text(),re.M),"source version is not 0.1.91")
    module=(src/"e2e/src/material.rs").read_text(); registry=module.split("pub const STEPS: &[&str] = &[",1)[1].split("];",1)[0]
    need(re.findall(r'"M(\d+)"',registry)==[str(i) for i in range(1,407) if i!=23],"source Material registry is not ordered M1-M406 except M23")
    return src,index,entries
def build_receipts(kit,pins):
    b=Path(pins["build_root"]).resolve(strict=True); need((b/"BUILD-COMPLETE").read_text().splitlines()==[pins["tree"],pins["source_manifest_sha256"]],"build marker does not bind generated source")
    expected_marker=[pins["tree"],pins["source_manifest_sha256"]]
    need((b/"stock-complete").read_text().splitlines()==expected_marker and (b/"metal-complete").read_text().splitlines()==expected_marker,"stock or Metal build marker differs")
    source_log=(b/"source-before.log").read_bytes()
    for name in ("source-after.log","source-stock-after.log","source-metal-after.log"):
        need((b/name).read_bytes()==source_log,f"source manifest differs after build phase: {name}")
    build_script=kit/"build-foreground.sh"
    need(sha(build_script)==BUILD_SCRIPT_SHA==pins["build_script_sha256"],"foreground build script differs from the pinned reproduction script")
    stock=verify_manifest(b,b/"stock.sha256"); gpu=verify_manifest(b/"gpu",b/"gpu.sha256")
    need(len(stock)==5 and "stock/debug/surface-e2e" in stock and "stock/web/release/material-gallery/index.html" in stock,"stock artifact manifest differs")
    check=test_summary(b/"check.log"); need(check["passed"]>0 and check["ignored"]>=0,"workspace test log is empty")
    metal={}
    for name,expected in (("offscreen.log",METAL_OFFSCREEN),("text-selection.log",METAL_SELECTION)):
        p=b/"gpu"/name; text=p.read_text(errors="replace"); summary=test_summary(p)
        found=re.findall(r"test ([A-Za-z0-9_:]+) \.\.\. ok$",text,re.M); adapters=set(re.findall(r"AdapterInfo \{[^\n]*backend: Metal \}",text))
        need(set(found)==expected and len(found)==len(expected) and len(adapters)==1 and 'name: "Apple M1 Max"' in next(iter(adapters)) and summary["ignored"]==0,f"{name} does not contain exact named real-Metal tests")
        metal[name]={**summary,"names":found,"adapter":next(iter(adapters))}
    need(sum(x["passed"] for x in metal.values())==20,"expected 20 named real-Metal tests")
    focused={name:test_summary(b/name) for name in ("tab-bar-tests.log","tab-page-swipe-tests.log","gallery-launch-tests.log")}
    logs=[]
    for p in sorted(b.glob("*.log")):
        logs.append({"name":p.name,"sha256":sha(p)})
    need({x["name"] for x in logs}>={"check.log","native-check.log","native.log","web.log","wasm-check.log","fmt.log","tab-bar-tests.log","tab-page-swipe-tests.log","gallery-launch-tests.log"},"required build logs are missing")
    native_manifest=b/"native/SHA256SUMS"; native=verify_manifest(native_manifest.parent,native_manifest)
    need(set(native)=={"surface-material-gallery","surface-devtools"},"native binary manifest differs")
    for n,h in stock.items(): need((b/n).is_file() and sha(b/n)==h,f"stock binary checksum differs before exclusion: {n}")
    for n,h in native.items(): need((b/"native"/n).is_file() and sha(b/"native"/n)==h,f"native binary checksum differs before exclusion: {n}")
    return {"stock_manifest_sha256":sha(b/"stock.sha256"),"stock_files":len(stock),"workspace_check":check,"gpu_manifest_sha256":sha(b/"gpu.sha256"),"gpu_files":len(gpu),"metal_logs":metal,"focused_tests":focused,"build_script_sha256":BUILD_SCRIPT_SHA,"native_manifest_sha256":sha(native_manifest),"logs":logs}
def bundle(src,base,head,branch,dest):
    out=dest/"source.bundle"; patch=dest/"forward.patch"
    ref="refs/heads/"+branch
    need(subprocess.check_output(["git","-C",str(src),"rev-parse",ref],text=True).strip()==head,"bundle branch does not point at exact source")
    subprocess.run(["git","-C",str(src),"bundle","create",str(out),"HEAD",ref],check=True,capture_output=True,text=True)
    with patch.open("xb") as f: subprocess.run(["git","-C",str(src),"diff","--binary",base,head],stdout=f,check=True)
    return out,patch
def stage(a):
    kit=a.kit.resolve(strict=True); pins=data(kit/"pins-foreground.json"); out=a.out.resolve()
    need(out.is_relative_to(PREP) and out.parent==PREP and out.name=="package-q91-foreground" and not out.exists(),"output must be the fresh package-q91-foreground path")
    src,index,entries=check_source(kit,pins); build=build_receipts(kit,pins)
    nc=kit/"native/config-foreground.json"; nr=kit/"native/run-foreground"; bc=kit/"browser/config-foreground.json"; br=kit/"browser/run-foreground"
    need(nc.is_file() and nr.is_dir() and bc.is_file() and br.is_dir(),"generated foreground config/run files are incomplete")
    ncfg=data(nc); bcfg=data(bc)
    for cfg in (ncfg,bcfg): need((cfg["source_commit"],cfg["source_tree"],cfg["source_files"])==(pins["head"],pins["tree"],pins["source_files"]),"runtime config source pins differ")
    need(Path(ncfg["source"]).resolve()==src and Path(bcfg["source"]).resolve()==src and Path(bcfg["source_manifest"]).resolve()==index and bcfg["source_sha256"]==pins["source_manifest_sha256"],"runtime configs do not bind generated source")
    need(Path(bcfg["build_root"]).resolve()==Path(pins["build_root"]).resolve() and Path(bcfg["build_manifest"]).resolve()==(Path(pins["build_root"])/"stock.sha256").resolve(),"Browser config does not bind foreground build")
    stock_manifest=Path(pins["build_root"])/"stock.sha256"
    need(sha(stock_manifest)==bcfg["build_sha256"] and len(rows(stock_manifest))==bcfg["build_files"],"Browser build manifest pin differs")
    need(ncfg["binary_sha256"]==build["native_manifest_sha256"],"native binary manifest does not match build receipt")
    # Validate runtime with the supplied q91 donor verifiers, without launching anything.
    sys.path.insert(0,str(kit/"native")); nmod=runpy.run_path(str(kit/"native/tab_page_swipe_native.py")); nresult=nmod["verify"](nr,nc,sha(nc),sha(nr/"SHA256SUMS")); nreport=data(nr/"report.json")
    sys.path.insert(0,str(kit/"browser")); bmod=runpy.run_path(str(kit/"browser/browser.py")); binputs=bmod["inputs"](argparse.Namespace(config=bc,config_sha256=sha(bc))); obs=data(br/"headless-window-observation.json"); bresult=json.loads(json.dumps(bmod["verify_run"](br,obs,binputs,br)))
    swipe_report=br/"artifacts/browser-material-tab-page-swipe.json"; swipe_sha=sha(swipe_report)
    swipe=json.loads(json.dumps(runpy.run_path(str(kit/"browser/verify_tab_page_swipe.py"))["verify_tab_page_swipe"](br/"artifacts",bresult["browser"])))
    need(bresult["material_steps"]==405 and bresult["tab_page_swipe"]==swipe,"q91 Browser 405-step or independent page-swipe readback differs")
    need(nreport["source_commit"]==pins["head"] and nreport["source_tree"]==pins["tree"] and nreport["binary_sha256"]==ncfg["binary_sha256"],"native report source/binary differs")
    tmp=Path(tempfile.mkdtemp(prefix=".q91-foreground-stage-",dir=PREP)); (tmp/"source").mkdir()
    copy(index,tmp/"source/source.sha256"); bun,pat=bundle(src,pins["parent"],pins["head"],pins["branch"],tmp); shutil.move(bun,tmp/"source/source.bundle"); shutil.move(pat,tmp/"source/forward.patch")
    bo=tmp/"build"; bo.mkdir(); bdir=Path(pins["build_root"]).resolve(strict=True)
    for name in ("BUILD-COMPLETE","stock-complete","metal-complete","source-before.log","source-after.log","source-stock-after.log","source-metal-after.log","stock.sha256","gpu.sha256"):
        copy(bdir/name,bo/name)
    tree(bdir/"gpu",bo/"gpu"); (bo/"native").mkdir(); copy(bdir/"native/SHA256SUMS",bo/"native/SHA256SUMS")
    for p in bdir.glob("*.log"): copy(p,bo/"logs"/p.name)
    no=tmp/"native"; no.mkdir(); copy(nc,no/"config.json"); copy(bdir/"native/SHA256SUMS",no/"build/SHA256SUMS"); tree(nr,no/"run")
    nt=no/"tools"; nt.mkdir();
    for p in (kit/"native").rglob("*.py"):
        if "run-foreground" not in p.parts: copy(p,nt/p.relative_to(kit/"native"))
    native_tools_sha=tools_seal(nt)
    bo2=tmp/"browser"; bo2.mkdir(); copy(bc,bo2/"config.json"); runout=bo2/"run"; runout.mkdir()
    for name in ("invocation.json","inputs-after.json","verified-tab-page-swipe-stock.json","headless-window-observation.json","runner.log"): copy(br/name,runout/name)
    tree(br/"artifacts",runout/"artifacts"); tree(br/"guard-ledger",runout/"guard-ledger")
    bt=bo2/"tools"; bt.mkdir()
    for p in (kit/"browser").rglob("*"):
        if p.is_file() and p.suffix in {".py",".txt",".sh"} and "run-foreground" not in p.parts: copy(p,bt/p.relative_to(kit/"browser"))
    browser_tools_sha=tools_seal(bt)
    qout=tmp/"inherited/q90-badge"; tree(Q90,qout)
    hist=tmp/"history/q91-r1-format-only"; (hist/"source").mkdir(parents=True); (hist/"build").mkdir()
    copy(R1_HISTORY/"source/source-q91-r1.sha256",hist/"source/source.sha256"); copy(R1_HISTORY/"build/r1-fmt-failure.log",hist/"build/fmt-failure.log")
    need(sha(hist/"source/source.sha256")==R1_MANIFEST_SHA and sha(hist/"build/fmt-failure.log")==R1_FMT_SHA,"historical q91 R1 records differ")
    pinsout={"source":{"commit":pins["head"],"tree":pins["tree"],"parent":pins["parent"],"parent_tree":pins["parent_tree"],"parent_parent":pins["parent_parent"],"branch":pins["branch"],"manifest_sha256":pins["source_manifest_sha256"],"files":pins["source_files"],"bundle_sha256":sha(tmp/"source/source.bundle"),"patch_sha256":sha(tmp/"source/forward.patch")},"build":build,
       "native":{"config_sha256":sha(nc),"archive_sha256":sha(nr/"SHA256SUMS"),"tools_sha256":native_tools_sha,"result":nresult},
       "browser":{"config_sha256":sha(bc),"tools_sha256":browser_tools_sha,"inputs":binputs,"result":bresult,"tab_page_swipe_report_sha256":swipe_sha,"tab_page_swipe":swipe,"original_run_path":str(br)},
       "history":{"q91_r1_manifest_sha256":R1_MANIFEST_SHA,"q91_r1_fmt_failure_sha256":R1_FMT_SHA,"acceptance":False},
       "inherited_q90":{"package_seal":Q90_SEAL,"source_commit":"ce406bdba28599fda0e95f7e2fb5c0dc6f455b35","source_tree":"152995458477230601b6cdd53b2f4751e284094a"}}
    (tmp/"pins.json").write_text(json.dumps(pinsout,indent=2,sort_keys=True)+"\n")
    copy(PREP/"readback_q91_foreground.py",tmp/"readback.py")
    repro=tmp/"reproduction"; repro.mkdir()
    for name in ("README.md","build-foreground.sh","prepare-foreground.sh","replay-native-foreground.sh","replay-browser-foreground.sh","pin-foreground.py","pins-foreground.json","source.sha256"):
        copy(kit/name,repro/name)
    copy(PREP/"stage_q91_foreground.py",repro/"stage_q91_foreground.py")
    copy(PREP/"readback_q91_foreground.py",repro/"readback_q91_foreground.py")
    (tmp/"README.txt").write_text(f"""q91 exact-source foreground package. Source {pins['head']} / {pins['tree']} parent {pins['parent']}; 729 files; manifest {pins['source_manifest_sha256']}. It contains the ordered 405-step M1-M406 Browser proof, the M405/M406 original report and PNG checks, native settled keyboard and panel pixel receipts, and 20 named real-Metal tests. q90 Badge evidence remains independently sealed under inherited/q90-badge. No compiled binaries or Chrome profile are included.

The native evidence checks keyboard selection, settled panel rendering, repeated screenshots and pixel readback through Page.screenshot, CLI and MCP. It does not test native pointer or touch swipe. Browser M405/M406 checks trusted mouse and touch input and original WebGPU samples.

The package includes the exact foreground source bundle, build receipts, build-foreground.sh, runtime evidence, offline readback and reproduction helpers. Build outputs are pinned to /tmp/surface-q91-foreground-build. Run stock and metal build phases, bind with prepare-foreground.sh, run native and Browser replay, then run the focused phase after Chrome has closed. The scripts and exact pins are sealed under reproduction/.

Offline package check: python3 -E -B readback.py --root PACKAGE --seal SHA256SUMS_SHA
""")
    idx=tmp/"SHA256SUMS"; idx.write_text("".join(f"{sha(p)}  {p.relative_to(tmp).as_posix()}\n" for p in sorted((p for p in tmp.rglob("*") if p.is_file() and p!=idx),key=lambda p:p.relative_to(tmp).as_posix())))
    seal=sha(idx); result=runpy.run_path(str(tmp/"readback.py"))["verify_package"](tmp,seal)
    out.mkdir(mode=0o700)
    try:
        os.replace(tmp,out)
    except Exception:
        out.rmdir()
        raise
    print(json.dumps({"package":str(out),"seal":seal,"result":result},indent=2,ensure_ascii=False))
def buildroot(kit,pins): return Path(pins["build_root"]).resolve()
def main():
    p=argparse.ArgumentParser(description=__doc__); p.add_argument("--kit",type=Path,required=True); p.add_argument("--out",type=Path,required=True); stage(p.parse_args())
if __name__=="__main__":main()
