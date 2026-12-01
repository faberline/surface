#!/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
"""Create isolated M454/M455 diagnostic checkout after R2 pins are known."""
import argparse, hashlib, json, pathlib, subprocess, sys

PYTHON = pathlib.Path('/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3')
KIT = pathlib.Path(__file__).resolve().parent
STOCK = pathlib.Path('/tmp/surface-md3-recovery/standard-fab-v01105-prebuild')
R2_MODULE_SHA256 = '8d618da7f5e90012bb3496ed9dad9c7613eeb0b87d0612243a66e2591f7134f2'

def run(*args, cwd=None):
    return subprocess.check_output(args, cwd=cwd, text=True).strip()
def need(ok, msg):
    if not ok: raise SystemExit(msg)
def sha(path): return hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()
def source_manifest(root):
    files = run('git','ls-files','-z',cwd=root).split('\0')
    rows=[]
    for name in sorted(n for n in files if n):
        p=pathlib.Path(root)/name
        if p.is_file(): rows.append(f'{sha(p)}  {name}\n')
    return ''.join(rows).encode()
def replace_once(path, old, new):
    s=path.read_text(); need(s.count(old)==1, f'expected one patch anchor in {path}')
    path.write_text(s.replace(old,new))

p=argparse.ArgumentParser()
p.add_argument('--source',required=True,type=pathlib.Path)
p.add_argument('--commit',required=True); p.add_argument('--tree',required=True); p.add_argument('--parent',required=True)
p.add_argument('--source-manifest-sha256',required=True)
p.add_argument('--out',type=pathlib.Path,default=KIT/'diagnostic-source')
a=p.parse_args()
src=a.source.resolve(); out=a.out.resolve()
need(PYTHON.resolve()==pathlib.Path(sys.executable).resolve(), 'wrong Python interpreter')
need(run('git','rev-parse','HEAD',cwd=src)==a.commit, 'source HEAD differs')
need(run('git','rev-parse','HEAD^{tree}',cwd=src)==a.tree, 'source tree differs')
need(run('git','rev-parse','HEAD^',cwd=src)==a.parent, 'source parent differs')
need(not run('git','status','--porcelain',cwd=src), 'source checkout is dirty')
manifest=source_manifest(src)
need(hashlib.sha256(manifest).hexdigest()==a.source_manifest_sha256, 'source manifest pin differs')
module=src/'e2e/src/material_fab_contrast.rs'
need(module.is_file() and sha(module)==R2_MODULE_SHA256, 'M454/M455 module bytes differ from exact R2 source')
need(run('git','diff','--name-only',a.parent,a.commit,cwd=src)=='e2e/src/material_fab_contrast.rs',
     'R2 changes application source or scope')
need(not out.exists(), 'diagnostic output already exists; choose a new output path')
# Verify all sealed .105 web files before cloning or patching.
complete=STOCK/'build/BUILD-COMPLETE'; stock_manifest=STOCK/'build/stock.sha256'
need(complete.is_file() and stock_manifest.is_file(), '.105 BUILD-COMPLETE or stock manifest missing')
need(complete.read_text().splitlines()==['e2fbbd5911e664597b92c4751762a33c0597facf','610435500478fb13a0973ad5c8bfed6ec9db61b311dd51c9cc1d0b2876d97f21'], '.105 build seal differs')
rows=[]
manifest_names=set()
for line in stock_manifest.read_text().splitlines():
    digest, rel=line.split('  ',1)
    if rel.startswith('stock/web/release/material-gallery/'):
        file=STOCK/'build'/rel
        need(file.is_file() and sha(file)==digest, f'sealed web asset mismatch: {rel}')
        manifest_names.add(str(file.resolve()))
        rows.append({'path':str(file),'sha256':digest})
need(len(rows)==4, 'sealed material-gallery asset set differs')
web_root=STOCK/'build/stock/web/release/material-gallery'
actual_names={str(f.resolve()) for f in web_root.rglob('*') if f.is_file()}
need(actual_names==manifest_names, 'sealed material-gallery file inventory differs')
# Preserve source history and exact commit in isolated checkout.
run('git','clone','--no-hardlinks',str(src),str(out))
run('git','checkout','--detach',a.commit,cwd=out)
main=out/'e2e/src/main.rs'; material=out/'e2e/src/material.rs'
replace_once(main,'suites: smoke ime material bridge-native bridge-native-compact bridge-web\n        devtools-native devtools-headless\n','suites: smoke ime material fab-contrast-focused bridge-native bridge-native-compact bridge-web\n        devtools-native devtools-headless\n')
replace_once(main,'const SUITES: [&str; 8] = [','const SUITES: [&str; 9] = [')
replace_once(main,'    "material",\n','    "material",\n    "fab-contrast-focused",\n')
replace_once(main,'        _ => bridge::WEB_STEPS,','        "fab-contrast-focused" => material::FAB_CONTRAST_STEPS,\n        _ => bridge::WEB_STEPS,')
replace_once(main,'if matches!(suite, "smoke" | "ime" | "material") && chrome.is_none() {','if matches!(suite, "smoke" | "ime" | "material" | "fab-contrast-focused") && chrome.is_none() {')
replace_once(main,'        "material" => material::run(env, chrome.as_ref().context("no browser")?).await,','        "material" => material::run(env, chrome.as_ref().context("no browser")?).await,\n        "fab-contrast-focused" => material::run_fab_contrast_focused(env, chrome.as_ref().context("no browser")?).await,')
# Focused helper serves the sealed gallery and invokes the unchanged module only.
anchor='pub async fn run(env: &Env, chrome: &Chrome) -> Result<()> {\n'
helper='pub async fn run_fab_contrast_focused(env: &Env, chrome: &Chrome) -> Result<()> {\n    let (_server, url) = env.serve("material-gallery")?;\n    material_fab_contrast::run(env, chrome, &url).await\n}\n\n'
replace_once(material,anchor,helper+anchor)
replace_once(material,'const STATE: &str = "JSON.parse(window.gallery.inspect())";\n','const STATE: &str = "JSON.parse(window.gallery.inspect())";\npub const FAB_CONTRAST_STEPS: &[&str] = &material_fab_contrast::STEPS;\n')
need(run('git','diff','--name-only',cwd=out).splitlines()==['e2e/src/main.rs','e2e/src/material.rs'], 'diagnostic patch touched files outside the two allowed files')
need(sha(out/'e2e/src/material_fab_contrast.rs')==sha(module), 'M454/M455 module bytes changed')
config={'scope':'focused-only diagnostic; not full acceptance','source_commit':a.commit,'source_tree':a.tree,'source_parent':a.parent,'source_manifest_sha256':a.source_manifest_sha256,'diagnostic_paths':['e2e/src/main.rs','e2e/src/material.rs'],'diagnostic_file_sha256':{'e2e/src/main.rs':sha(main),'e2e/src/material.rs':sha(material)},'unchanged_module_sha256':sha(module),'web_assets':rows,'build_complete_sha256':sha(complete),'stock_manifest_sha256':sha(stock_manifest),'python':str(PYTHON)}
(KIT/'pins.json').write_text(json.dumps(config,indent=2)+'\n')
print(json.dumps(config,indent=2))
