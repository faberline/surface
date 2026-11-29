#!/usr/bin/env python3
"""Offline q91 foreground source, runtime, Metal, Browser, and inherited Badge checks."""
import hashlib,json,re,runpy,subprocess,sys,tempfile
from pathlib import Path
HEX=re.compile(r"[0-9a-f]{64}\Z")
Q91_COMMIT="a9531468ab65e0d95e2b8a8fbf75a91c32af7cf9"; Q91_PARENT="499dd3979b2bf0a715bc04a290c626f85a9634c0"; Q91_MANIFEST="6cc39307bd15269e1465cbdd09b4cd71dceb145478a278d0b26ca6c47886f258"; Q91_TREE="dea43b705fb118653a7341e104104cfc5536095f"; Q90_TREE="152995458477230601b6cdd53b2f4751e284094a"; Q272_PARENT="4f4b2d354f173a4e902c99110b8edcd961bc2e3f"
BUILD_SCRIPT_SHA="49631f2352013ed3193a080cc7b203f96321d29bcab955baecefa9501f3a8ac6"
Q90_SEAL="3859590b15df61ec0e1c60c3d46c4d16504e4edd3840e1ce5757a6ab0c64b168"
R1_MANIFEST_SHA="7547fdea64ec96c998376b9a9e39ae4152cc0fa2ee388ff9595c4841dd5a445e"
R1_FMT_SHA="40b439fa654c863535b280d29b848e91d53e6a6764dfbcc8a89c72d9db67b10c"
def need(ok,msg):
    if not ok: raise RuntimeError(msg)
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def data(p): return json.loads(Path(p).read_text())
def rows(p):
    d={}; ns=[]
    for line in Path(p).read_text().splitlines():
        m=re.fullmatch(r"([0-9a-f]{64})  (.+)",line); need(m is not None,f"bad manifest row: {p}")
        h,n=m.groups(); q=Path(n); need(not q.is_absolute() and ".." not in q.parts and n not in d,"unsafe checksum path"); d[n]=h; ns.append(n)
    need(ns and ns==sorted(ns),f"empty or unsorted manifest: {p}"); return d
def inventory(root,index,expected=None):
    root=Path(root).resolve(strict=True); index=Path(index).resolve(strict=True)
    if expected: need(sha(index)==expected,"inventory seal differs")
    d=rows(index)
    for n,h in d.items():
        p=root/n; need(p.is_file() and not p.is_symlink() and p.resolve().is_relative_to(root) and sha(p)==h,f"inventory member differs: {n}")
    actual={p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file() and p!=index}
    need(actual==set(d),"sealed inventory has extra or missing members"); return d
def source_check(root,pins):
    s=pins["source"]; need((s["tree"],s["parent_tree"],s["parent_parent"])==(Q91_TREE,Q90_TREE,Q272_PARENT),"source lineage pins differ")
    need((s["commit"],s["parent"],s["branch"],s["manifest_sha256"],s["files"])==(Q91_COMMIT,Q91_PARENT,"codex/md3-tab-page-swipe-v0191-foreground-candidate",Q91_MANIFEST,729),"source commit, parent, branch, manifest or count differs")
    m=root/"source/source.sha256"; bundle=root/"source/source.bundle"; patch=root/"source/forward.patch"
    need(sha(m)==s["manifest_sha256"] and sha(bundle)==s["bundle_sha256"] and sha(patch)==s["patch_sha256"],"source seals differ")
    hashes=rows(m); need(len(hashes)==s["files"] and s["files"]>0,"source manifest count differs")
    advertised=subprocess.check_output(["git","bundle","list-heads",str(bundle)],text=True).splitlines()
    heads={tuple(line.split(maxsplit=1)) for line in advertised}
    need((s["commit"],"refs/heads/"+s["branch"]) in heads,"bundle does not advertise the exact named source branch")
    with tempfile.TemporaryDirectory(prefix="q91-source-readback-",dir="/tmp") as td:
        c=Path(td)/"source"; subprocess.run(["git","clone","--quiet","--no-checkout",str(bundle),str(c)],check=True,capture_output=True,text=True); subprocess.run(["git","-C",str(c),"bundle","verify",str(bundle)],check=True,capture_output=True,text=True)
        subprocess.run(["git","-C",str(c),"switch","--quiet","--detach",s["commit"]],check=True,capture_output=True,text=True)
        actual=subprocess.check_output(["git","-C",str(c),"rev-parse","HEAD","HEAD^{tree}","HEAD^"],text=True).splitlines(); need(actual==[s["commit"],Q91_TREE,s["parent"]],"bundle head/tree/parent differs")
        for n,h in hashes.items(): need(sha(c/n)==h,f"source member differs: {n}")
        subprocess.run(["git","-C",str(c),"switch","--quiet","--detach",s["parent"]],check=True)
        need(subprocess.check_output(["git","-C",str(c),"rev-parse","HEAD^{tree}"],text=True).strip()==Q90_TREE,"q90 parent tree differs")
        subprocess.run(["git","-C",str(c),"apply","--index",str(patch)],check=True); need(subprocess.check_output(["git","-C",str(c),"write-tree"],text=True).strip()==Q91_TREE,"source patch does not recreate exact tree")
    return len(hashes)
def test_totals(p):
    t=Path(p).read_text(errors="replace"); a=re.findall(r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;",t,re.M)
    need(a and all(x[0]=="ok" and x[2]=="0" for x in a),f"test log failure: {p}")
    return {"summaries":len(a),"passed":sum(int(x[1]) for x in a),"failed":0,"ignored":sum(int(x[3]) for x in a),"sha256":sha(p)}
def verify_build(root,pins):
    b=root/"build"; s=pins["source"]
    need((b/"BUILD-COMPLETE").read_text().splitlines()==[s["tree"],s["manifest_sha256"]],"build marker differs")
    marker=[s["tree"],s["manifest_sha256"]]
    need((b/"stock-complete").read_text().splitlines()==marker and (b/"metal-complete").read_text().splitlines()==marker,"stock or Metal completion marker differs")
    source_log=(b/"source-before.log").read_bytes()
    for name in ("source-after.log","source-stock-after.log","source-metal-after.log"):
        need((b/name).read_bytes()==source_log,f"source manifest differs after build phase: {name}")
    need(sha(root/"reproduction/build-foreground.sh")==BUILD_SCRIPT_SHA==pins["build"]["build_script_sha256"],"foreground build script seal differs")
    need(sha(b/"stock.sha256")==pins["build"]["stock_manifest_sha256"],"stock manifest SHA differs")
    stock=rows(b/"stock.sha256"); need(len(stock)==5 and "stock/debug/surface-e2e" in stock and "stock/web/release/material-gallery/index.html" in stock,"stock inventory differs")
    need(sha(b/"gpu.sha256")==pins["build"]["gpu_manifest_sha256"],"GPU manifest SHA differs")
    gpu=inventory(b/"gpu",b/"gpu.sha256",pins["build"]["gpu_manifest_sha256"])
    metal={}
    for name,expected in (("offscreen.log",pins["build"]["metal_logs"]["offscreen.log"]["names"]),("text-selection.log",pins["build"]["metal_logs"]["text-selection.log"]["names"])):
        p=b/"gpu"/name; tests=re.findall(r"test ([A-Za-z0-9_:]+) \.\.\. ok$",p.read_text(errors="replace"),re.M); result=test_totals(p)
        need(tests==expected and result["ignored"]==0,f"named Metal tests differ: {name}")
        adapters=set(re.findall(r"AdapterInfo \{[^\n]*backend: Metal \}",p.read_text(errors="replace")))
        need(len(adapters)==1 and 'name: "Apple M1 Max"' in next(iter(adapters)),f"Metal adapter differs: {name}")
        metal[name]={**result,"names":tests,"adapter":next(iter(adapters))}
        need(metal[name]==pins["build"]["metal_logs"][name],f"Metal log receipt differs: {name}")
    need(sum(x["passed"] for x in metal.values())==20,"Metal total is not 20")
    check=test_totals(b/"logs/check.log"); need(check==pins["build"]["workspace_check"],"workspace test receipt differs")
    focused={name:test_totals(b/"logs"/name) for name in ("tab-bar-tests.log","tab-page-swipe-tests.log","gallery-launch-tests.log")}
    need(focused==pins["build"]["focused_tests"],"focused Rust test receipts differ")
    for item in pins["build"]["logs"]: need(sha(b/"logs"/item["name"])==item["sha256"],f"build log differs: {item['name']}")
    need(not (b/"stock").exists(),"compiled stock binaries are included")
    need(set(rows(b/"native/SHA256SUMS"))=={"surface-material-gallery","surface-devtools"},"native binary manifest members differ")
    return {"workspace_check":check,"focused_tests":focused,"build_script_sha256":BUILD_SCRIPT_SHA,"metal":metal,"stock_files":len(stock),"gpu_files":len(gpu)}
def verify_native(root,pins):
    n=root/"native"; need(sha(n/"config.json")==pins["native"]["config_sha256"],"native config seal differs")
    need(sha(n/"build/SHA256SUMS")==pins["build"]["native_manifest_sha256"],"native binary manifest seal differs")
    need(set(rows(n/"build/SHA256SUMS"))=={"surface-devtools","surface-material-gallery"},"native binary manifest set differs")
    cfg=data(n/"config.json"); src=pins["source"]
    need((cfg["source_commit"],cfg["source_tree"],cfg["source_files"],cfg["binary_sha256"])==(src["commit"],src["tree"],src["files"],pins["build"]["native_manifest_sha256"]),"native config does not bind source and binary manifest")
    tool=n/"tools"; need(sha(tool/"TOOLS.sha256")==pins["native"]["tools_sha256"],"native tool manifest seal differs")
    for name,h in rows(tool/"TOOLS.sha256").items(): need(sha(tool/name)==h,f"native readback tool differs: {name}")
    sys.path.insert(0,str(tool)); mod=runpy.run_path(str(tool/"tab_page_swipe_native.py"))
    result=mod["verify"](n/"run",n/"config.json",pins["native"]["config_sha256"],pins["native"]["archive_sha256"])
    need(result==pins["native"]["result"],"native pixel/state readback differs")
    return result
def verify_browser(root,pins):
    b=root/"browser"; run=b/"run"; need(sha(b/"config.json")==pins["browser"]["config_sha256"],"Browser config seal differs")
    need(sha(b/"tools/TOOLS.sha256")==pins["browser"]["tools_sha256"],"Browser tools seal differs")
    for name,h in rows(b/"tools/TOOLS.sha256").items(): need(sha(b/"tools"/name)==h,f"Browser tool differs: {name}")
    inv=data(run/"invocation.json"); after=data(run/"inputs-after.json"); inputs=inv["inputs"]
    need(inputs==after==pins["browser"]["inputs"],"Browser source/build inputs differ")
    cfg=data(b/"config.json"); src=pins["source"]
    need((inputs["source_commit"],inputs["source_tree"],inputs["source_sha256"],inputs["source_files"])==(src["commit"],src["tree"],src["manifest_sha256"],src["files"]),"Browser source input pins differ")
    need(inputs["build_sha256"]==pins["build"]["stock_manifest_sha256"] and inputs["build_files"]==pins["build"]["stock_files"],"Browser stock build pin differs")
    need(inputs["source_path"]==cfg["source"] and inputs["build_path"]==cfg["build_root"] and inputs["config_sha256"]==pins["browser"]["config_sha256"] and inputs["web_root"]==cfg["web_root"],"Browser configured paths/config differ")
    need(inputs["runner_sha256"]==rows(root/"build/stock.sha256")["stock/debug/surface-e2e"],"Browser runner hash differs from stock manifest")
    tool_pins=(("browser.py","verifier_sha256"),("evidence_common.py","common_helper_sha256"),("observe-focused-original.py","guard_sha256"),("verify_tab_page_swipe.py","tab_page_swipe_reader_sha256"))
    for name,key in tool_pins: need(inputs[key]==sha(b/"tools"/name),f"Browser input tool pin differs: {name}")
    obs=data(run/"headless-window-observation.json"); need(obs["stock_exit"]==0 and not obs["problems"] and not obs["visible_owned_windows"] and not obs["remaining_observed_processes"],"headless window/process cleanup differs")
    events=sorted(obs["guard_events"],key=lambda x:x["pid"]); ledger=sorted((data(p) for p in (run/"guard-ledger").glob("*.json")),key=lambda x:x["pid"])
    need(len(events)==1 and events[0]["role"]=="chrome-primary" and events[0]["allowed"] and events==ledger,"Chrome guard ledger differs")
    log=(run/"runner.log").read_text(errors="replace"); steps=re.findall(r"^  \[(M\d+)\]",log,re.M); expected=[f"M{i}" for i in range(1,407) if i!=23]
    need(steps==expected,"Browser log lacks the ordered 405 steps through M406")
    receipt=data(run/"verified-tab-page-swipe-stock.json"); need(receipt==pins["browser"]["result"] and receipt["material_steps"]==405,"Browser stock receipt differs")
    sys.path.insert(0,str(b/"tools")); mod=runpy.run_path(str(b/"tools/browser.py")); prof=Path(events[0]["profile"]); tmp=next(p for p in prof.parents if p.name=="tmp").parent
    result=json.loads(json.dumps(mod["verify_run"](run,obs,inputs,tmp))); need(result==receipt,"offline full Browser verifier differs")
    report=run/"artifacts/browser-material-tab-page-swipe.json"; need(sha(report)==pins["browser"]["tab_page_swipe_report_sha256"],"M405/M406 report seal differs")
    swipe=json.loads(json.dumps(runpy.run_path(str(b/"tools/verify_tab_page_swipe.py"))["verify_tab_page_swipe"](run/"artifacts",receipt["browser"])))
    need(swipe==pins["browser"]["tab_page_swipe"]==receipt["tab_page_swipe"],"independent M405/M406 PNG reader differs")
    return {"steps":405,"checks":receipt["checks"],"tab_page_swipe":swipe,"browser":receipt["browser"],"guard_events":len(events)}
def verify_package(root,seal):
    root=Path(root).resolve(strict=True); need(HEX.fullmatch(seal or "") and sha(root/"SHA256SUMS")==seal,"outer package seal differs")
    allrows=rows(root/"SHA256SUMS")
    for n,h in allrows.items(): need(sha(root/n)==h,f"package file differs: {n}")
    actual={p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file() and p!=root/"SHA256SUMS"}; need(actual==set(allrows),"package has unsealed/missing files")
    pins=data(root/"pins.json"); source=source_check(root,pins); build=verify_build(root,pins); native=verify_native(root,pins); browser=verify_browser(root,pins)
    q=root/"inherited/q90-badge"; need(sha(q/"SHA256SUMS")==Q90_SEAL,"inherited q90 badge archive seal differs")
    old=runpy.run_path(str(q/"readback.py"))["verify_package"](q,Q90_SEAL)
    oldpins=data(q/"pins.json"); need(oldpins["source"]["commit"]=="ce406bdba28599fda0e95f7e2fb5c0dc6f455b35" and oldpins["browser"]["result"]["badge_motion"],"inherited Badge source/reader evidence missing")
    hist=root/"history/q91-r1-format-only"; need(sha(hist/"source/source.sha256")==R1_MANIFEST_SHA and sha(hist/"build/fmt-failure.log")==R1_FMT_SHA and "Diff in" in (hist/"build/fmt-failure.log").read_text(errors="replace"),"historical R1 format record differs")
    need(pins["history"]=={"q91_r1_manifest_sha256":R1_MANIFEST_SHA,"q91_r1_fmt_failure_sha256":R1_FMT_SHA,"acceptance":False},"historical q91 R1 record is misclassified")
    return {"files":len(allrows),"source_files":source,"build":build,"native":native,"browser":browser,"history":"q91 R1 format failure retained separately, not accepted","inherited_q90_badge":old,"compiled_binaries_included":False}
def main():
    import argparse
    p=argparse.ArgumentParser(); p.add_argument("--root",type=Path,default=Path(__file__).resolve().parent); p.add_argument("--seal",required=True); a=p.parse_args()
    print(json.dumps(verify_package(a.root,a.seal),indent=2,ensure_ascii=False))
if __name__=="__main__":main()
