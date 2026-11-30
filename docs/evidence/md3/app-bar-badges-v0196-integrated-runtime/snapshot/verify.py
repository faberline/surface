#!/usr/bin/env python3
"""Create or independently verify a curated q96 evidence snapshot."""
import argparse, hashlib, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

COMMIT='d2227a786c471c9e20680fa98f543eac796e3d71'
TREE='f76553f5235ea3a4c035844d5752e1060ee95f52'
PARENT='0ce054cce43a25372fe8e074d03cd6263ae9c289 596c1c4a691442bcf68aa878a2ed8cf8b4bd460f'
SOURCE_SHA='ed5dd92e124ef52a5213d880c43e4ad6d9bc5b17df272e878bd9021ebc56fbad'
ROOT=Path(__file__).resolve().parent

REPRODUCE = r"""Full replay requires macOS with Xcode Command Line Tools and a Metal adapter. Use the integrated Browser kit, native kit, build script, a clean source checkout, and the source.sha256 file in this snapshot. Set absolute paths and use fresh output paths under your system temporary directory. Install Chrome, cap, Rust, the wasm target, Python 3 and Pillow. Run the native and Browser checks after the build.

export SOURCE=ABSOLUTE_SOURCE MANIFEST=ABSOLUTE_SOURCE_MANIFEST BUILD=ABSOLUTE_BUILD
export CARGO_TARGET_DIR=ABSOLUTE_ISOLATED_CARGO_TARGET
export Q96_SOURCE="$SOURCE" Q96_MANIFEST="$MANIFEST" Q96_BUILD="$BUILD"
export TOOLS=ABSOLUTE_EVIDENCE_TOOL_ROOT BUILD_SCRIPT=ABSOLUTE_BUILD_SCRIPT
export NATIVE_CONFIG=ABSOLUTE_FRESH_NATIVE_CONFIG NATIVE_RUN=ABSOLUTE_FRESH_NATIVE_RUN
export BROWSER_KIT=ABSOLUTE_FRESH_BROWSER_KIT BROWSER_RUN=ABSOLUTE_FRESH_BROWSER_RUN
export CHROME=ABSOLUTE_CHROME_EXECUTABLE
export COMMIT=d2227a786c471c9e20680fa98f543eac796e3d71 TREE=f76553f5235ea3a4c035844d5752e1060ee95f52
export PARENT="0ce054cce43a25372fe8e074d03cd6263ae9c289 596c1c4a691442bcf68aa878a2ed8cf8b4bd460f" SOURCE_SHA=ed5dd92e124ef52a5213d880c43e4ad6d9bc5b17df272e878bd9021ebc56fbad

# BUILD_SCRIPT is tools/build-q96-integrated.sh. TOOLS is the evidence directory's tools subdirectory. Use a fresh Cargo target under the local cap directory.
sh "$BUILD_SCRIPT" focused "$COMMIT" "$TREE" "$PARENT" "$MANIFEST" "$SOURCE_SHA" "$BUILD"
sh "$BUILD_SCRIPT" stock "$COMMIT" "$TREE" "$PARENT" "$MANIFEST" "$SOURCE_SHA" "$BUILD"

export BINARY_SHA=$(shasum -a 256 "$BUILD/native/SHA256SUMS" | awk '{print $1}')
python3 -B "$TOOLS/q96-native/create-config.py" --source "$SOURCE" --source-commit "$COMMIT" --source-tree "$TREE" --source-files 735 --binary-manifest "$BUILD/native/SHA256SUMS" --binary-sha256 "$BINARY_SHA" --out "$NATIVE_CONFIG"
sh "$TOOLS/q96-native/replay-native.sh" check-source "$NATIVE_CONFIG"
sh "$TOOLS/q96-native/replay-native.sh" check-inputs "$NATIVE_CONFIG"
sh "$TOOLS/q96-native/replay-native.sh" run "$NATIVE_CONFIG" "$NATIVE_RUN"
export NATIVE_SEAL=$(shasum -a 256 "$NATIVE_RUN/SHA256SUMS" | awk '{print $1}')
sh "$TOOLS/q96-native/replay-native.sh" verify "$NATIVE_CONFIG" "$NATIVE_RUN" "$NATIVE_SEAL"

cp -R "$TOOLS/browser" "$BROWSER_KIT"
python3 -B "$BROWSER_KIT/create-config.py" --out "$BROWSER_KIT/config.json"
export CONFIG_SHA=$(shasum -a 256 "$BROWSER_KIT/config.json" | awk '{print $1}')
python3 -E -B "$BROWSER_KIT/browser.py" --config "$BROWSER_KIT/config.json" --config-sha256 "$CONFIG_SHA" --check-inputs
python3 -E -B "$BROWSER_KIT/browser.py" --config "$BROWSER_KIT/config.json" --config-sha256 "$CONFIG_SHA" --run --chrome "$CHROME" --out "$BROWSER_RUN"
python3 -E -B "$BROWSER_KIT/browser.py" --config "$BROWSER_KIT/config.json" --config-sha256 "$CONFIG_SHA" --verify --out "$BROWSER_RUN"
"""

def need(x, msg):
    if not x: raise ValueError(msg)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def data(p): return json.loads(p.read_text())
def dump(p, x): p.write_text(json.dumps(x, indent=2, sort_keys=True, ensure_ascii=False)+'\n')
def run(argv):
    r=subprocess.run([str(x) for x in argv], capture_output=True, text=True)
    need(r.returncode == 0, 'input verifier failed: '+r.stderr[-1500:])
def inventory(root):
    result=[]
    for p in sorted(root.rglob('*')):
        need(not p.is_symlink(), 'symlink forbidden')
        if p.is_file() and p != root/'SHA256SUMS': result.append(f'{sha(p)}  {p.relative_to(root).as_posix()}')
    return result

def verify(root, seal):
    need(re.fullmatch('[0-9a-f]{64}',seal) and sha(root/'SHA256SUMS')==seal, 'seal differs')
    need((root/'SHA256SUMS').read_text().splitlines()==inventory(root), 'snapshot inventory differs')
    pins=data(root/'pins.json')
    need((pins['commit'],pins['tree'],' '.join(pins['parents']),pins['source_sha256'],pins['source_files'])==(COMMIT,TREE,PARENT,SOURCE_SHA,735),'source pins differ')
    need(sha(root/'source.sha256')==SOURCE_SHA and len((root/'source.sha256').read_text().splitlines())==735,'source manifest differs')
    raw=(root/'source.commit').read_bytes(); h=hashlib.sha1(b'commit '+str(len(raw)).encode()+b'\0'+raw).hexdigest()
    headers=raw.split(b'\n\n',1)[0].splitlines()
    need(h==COMMIT and b'tree '+TREE.encode() in headers and [x for x in headers if x.startswith(b'parent ')]==[b'parent '+value.encode() for value in PARENT.split()],'commit object differs')
    sys.path.insert(0,str(root/'verifier'))
    from verify_app_bar_badges import verify_app_bar_badges
    report=data(root/'browser/browser-material-app-bar-badges.json')
    need(verify_app_bar_badges(root/'browser',report['browser'])==data(root/'browser-result.json'),'browser readback differs')
    from verify_icon_only_tabs import verify_icon_only_tabs
    need(verify_icon_only_tabs(root/'browser', report['browser'])==data(root/'tabs-result.json'), 'tabs readback differs')
    suite=data(root/'browser-suite.json')
    need(suite['material_steps']==415 and suite['checks']>=415 and suite['headless_and_window_checks']=='passed' and suite['browser']==report['browser'] and re.fullmatch('[0-9a-f]{64}',suite['original_receipt_sha256']) and re.fullmatch('[0-9a-f]{64}',suite['original_runner_log_sha256']), 'browser suite summary differs')
    n=data(root/'native-summary.json')
    need(set(n['profiles'])=={'wide-light','compact-dark-rtl-200'}, 'native profiles differ')
    for profile, item in n['profiles'].items():
        need(set(item['captures'])=={'initial','inbox_acknowledged','both_acknowledged'}, 'native states differ')
        for state, c in item['captures'].items():
            p=root/'native'/c['name']; need(sha(p)==c['sha256'],'native PNG differs')
            from PIL import Image
            with Image.open(p) as im:
                need(im.format=='PNG' and list(im.size)==c['size'],'native PNG size differs')
                for sample in c.get('badge_pixels', {}).values():
                    need(list(im.convert('RGBA').getpixel(tuple(sample['point'])))==sample['rgba'],'native badge pixel differs')
            need(len(set(c['repeat_sha256']))==1 and c['repeat_sha256'][0]==c['sha256'] and set(c['transport_sha256'])=={'CLI','MCP','Page.screenshot'} and all(v==c['sha256'] for v in c['transport_sha256'].values()),'native repeat or transport differs')
    print(json.dumps({'status':'PASS','seal':seal}))

def stage(a):
    out=a.out.resolve(); need(out.parent==ROOT and not out.exists(),'output must be a fresh direct child of tool directory')
    source=a.source.resolve(strict=True); build=a.build.resolve(strict=True)
    def git(*args): return subprocess.check_output(['git','-C',str(source),*args],text=True).strip()
    need((git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('show','-s','--format=%P','HEAD'))==(COMMIT,TREE,PARENT) and not git('status','--porcelain','--untracked-files=all'),'source identity differs')
    manifest=a.manifest.read_bytes(); need(hashlib.sha256(manifest).hexdigest()==SOURCE_SHA and len(manifest.splitlines())==735,'source manifest differs')
    for line in manifest.decode().splitlines():
        h,name=line.split('  ',1); p=source/name
        need(not p.is_symlink() and p.is_file() and sha(p)==h,'source file differs: '+name)
    need((build/'BUILD-COMPLETE').read_text().splitlines()==[TREE,SOURCE_SHA],'build incomplete')
    native_config = data(a.native_config)
    browser_config = data(a.browser_config)
    binary_manifest = build/'native/SHA256SUMS'
    stock_manifest = build/'stock.sha256'
    need(Path(native_config['source']).resolve() == source
         and Path(native_config['binary_manifest']).resolve() == binary_manifest
         and native_config['binary_sha256'] == sha(binary_manifest), 'native config build differs')
    need(Path(browser_config['source']).resolve() == source
         and Path(browser_config['source_manifest']).resolve() == a.manifest.resolve()
         and Path(browser_config['build_root']).resolve() == build
         and Path(browser_config['build_manifest']).resolve() == stock_manifest
         and browser_config['build_sha256'] == sha(stock_manifest), 'browser config build differs')
    run([sys.executable,'-B',a.browser_tools/'browser.py','--config',a.browser_config,'--config-sha256',sha(a.browser_config),'--out',a.browser_run,'--verify'])
    run([a.native_tools/'replay-native.sh','verify',a.native_config,a.native_run,sha(a.native_run/'SHA256SUMS')])
    nr=data(a.native_run/'report.json'); need((nr['source_commit'],nr['source_tree'],nr['source_files'])==(COMMIT,TREE,735),'native source differs')
    need((browser_config['source_commit'],browser_config['source_tree'],browser_config['source_sha256'])==(COMMIT,TREE,SOURCE_SHA),'browser source differs')
    design=data(a.design); need(design['/gallery/app-bars/notification-badges']['html_sha256']=='495f78d0f76a479717c93dd74bebcf44cc044e088fde9d3daa7cae38f644c922','design differs')
    names=['app-bar-badge-tests.log','gallery-tests.log','material-registry.log','native-check.log','wasm-check.log','check.log','native.log','web.log','gpu/offscreen.log','gpu/text-selection.log']
    summaries={}
    for name in names:
        text=(build/name).read_text(errors='replace'); need(text and not re.search(r'(^|\n)(error:|error\[|FAILED|test result: FAILED)',text),'build log failed: '+name)
        summaries[name]={'sha256':sha(build/name),'test_results':re.findall(r'test result: ok\.[^\n]*',text),'finished':bool(re.search(r'Finished|test result: ok\.',text))}
        need(summaries[name]['finished'],'build completion absent: '+name)
    check=(build/'check.log').read_text(errors='replace')
    trace=(build/'check-command-trace.log').read_text(errors='replace') if (build/'check-command-trace.log').exists() else check
    need('provenance' in check.lower() and len(re.findall(r'^\+ cap cargo check --locked --target wasm32-unknown-unknown ', trace, re.M)) == 3, 'provenance or three Wasm checks missing')
    for name in ('offscreen.log','text-selection.log'):
        log=(build/'gpu'/name).read_text(errors='replace')
        need(re.search(r'test result: ok\. [1-9][0-9]* passed; 0 failed;',log) and 'metal' in log.lower(), 'GPU proof missing: '+name)
    with tempfile.TemporaryDirectory(prefix='.snapshot-',dir=ROOT) as tmp:
        p=Path(tmp); (p/'browser').mkdir(); (p/'native').mkdir(); (p/'verifier').mkdir()
        (p/'source.sha256').write_bytes(manifest); (p/'source.commit').write_bytes(subprocess.check_output(['git','-C',str(source),'cat-file','commit',COMMIT]))
        dump(p/'pins.json',{'commit':COMMIT,'tree':TREE,'parents':PARENT.split(),'source_sha256':SOURCE_SHA,'source_files':735})
        dump(p/'design.json',{'scope':'App bar notification badges','html_sha256':design['/gallery/app-bars/notification-badges']['html_sha256'],'verified_before_reanchoring':True}); dump(p/'build-results.json',summaries)
        (p/'reproduce.txt').write_text(REPRODUCE)
        for name in ('verify_app_bar_badges.py','verify_icon_only_tabs.py'):
            shutil.copyfile(a.browser_tools/name,p/'verifier'/name)
        (p/'verifier/evidence_common.py').write_text('import hashlib, json\ndef data(p): return json.loads(p.read_text())\ndef digest(p): return hashlib.sha256(p.read_bytes()).hexdigest()\ndef require(ok, message):\n    if not ok: raise ValueError(message)\n')
        receipt=a.browser_run/'verified-app-bar-badges-stock.json'
        full=data(receipt)
        need(full['material_steps']==415 and full['checks']>=415 and full['headless_and_window_checks']=='passed', 'full Browser replay summary differs')
        dump(p/'browser-suite.json', {k:full[k] for k in ('material_steps','checks','browser','headless_and_window_checks','chrome_samples')} | {'original_receipt_sha256':sha(receipt),'original_runner_log_sha256':sha(a.browser_run/'runner.log')})
        report=data(a.browser_run/'artifacts/browser-material-app-bar-badges.json')
        shutil.copyfile(a.browser_run/'artifacts/browser-material-app-bar-badges.json',p/'browser/browser-material-app-bar-badges.json')
        for key in ('wide','compact'):
            for name in report[key]['files']: shutil.copyfile(a.browser_run/'artifacts'/name,p/'browser'/name)
        for name in ('browser-material-tab-icon-only.json','material-tabs-icon-only-fixed-light.png','material-tabs-icon-only-scroll-dark-rtl-200.png'):
            shutil.copyfile(a.browser_run/'artifacts'/name,p/'browser'/name)
        sys.path.insert(0,str(p/'verifier')); from verify_app_bar_badges import verify_app_bar_badges
        from verify_icon_only_tabs import verify_icon_only_tabs
        dump(p/'tabs-result.json',verify_icon_only_tabs(p/'browser',report['browser']))
        dump(p/'browser-result.json',verify_app_bar_badges(p/'browser',report['browser']))
        ns={'original_report_sha256':sha(a.native_run/'report.json'),'original_seal_sha256':sha(a.native_run/'SHA256SUMS'),'profiles':{}}
        for profile in ('wide-light','compact-dark-rtl-200'):
            first=nr['runs']['1'][profile]; second=nr['runs']['2'][profile]
            item={'owners':first['owners'],'geometry':first['geometry'],'focus_retained':first['focus_retained'],'window_samples':first['window_samples'],'captures':{}}
            for state,c in first['captures'].items():
                name=c['name']; shutil.copyfile(a.native_run/'repeat-1'/profile/name,p/'native'/name)
                item['captures'][state]={'name':name,'size':[c['width'],c['height']],'sha256':c['sha256'],'repeat_sha256':[c['sha256'],second['captures'][state]['sha256']],'transport_sha256':{k:v['sha256'] for k,v in c['transport_pngs'].items()},'badge_pixels':c.get('badge_pixels',{})}
            ns['profiles'][profile]=item
        dump(p/'native-summary.json',ns)
        shutil.copyfile(Path(__file__),p/'verify.py')
        for f in p.rglob('*'):
            if f.is_file() and f.suffix in ('.json','.txt','.py'):
                need(not re.search(r'/(?:Users|private/tmp|tmp)/', f.read_text(errors='replace')), 'private absolute path in snapshot: '+f.name)
        (p/'SHA256SUMS').write_text('\n'.join(inventory(p))+'\n'); seal=sha(p/'SHA256SUMS'); verify(p,seal)
        os.rename(p,out)
    print(json.dumps({'status':'PASS','snapshot':str(out),'seal':seal}))

def main():
    parser=argparse.ArgumentParser(description=__doc__); sub=parser.add_subparsers(dest='mode',required=True)
    v=sub.add_parser('verify'); v.add_argument('snapshot',type=Path); v.add_argument('seal')
    s=sub.add_parser('stage')
    for k in ('source','manifest','build','browser-tools','browser-config','browser-run','native-tools','native-config','native-run','design','out'): s.add_argument('--'+k,type=Path,required=True)
    a=parser.parse_args(); verify(a.snapshot,a.seal) if a.mode=='verify' else stage(a)
if __name__=='__main__': main()
