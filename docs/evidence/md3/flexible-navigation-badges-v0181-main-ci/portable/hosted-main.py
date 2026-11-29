#!/usr/bin/env python3
"""Read-only collection and sealed offline readback for one exact q81 main push."""
import argparse, hashlib, json, math, re, runpy, shutil, subprocess, sys, tempfile
from pathlib import Path, PurePosixPath
from zipfile import ZipFile
from datetime import datetime

ROOT = Path(__file__).resolve().parent
REPO = 'faberline/surface'
HEAD = '4203ba1ec681eff3f0a56e87aee47b2596584157'
BASE = '15fe1b69f9e09de612f47a95fb5a5a61bbf55337'
TREE = '7003aaa98b356de153c57cdcfc195cc0f7ef476d'
BRANCH = 'codex/md3-flexible-nav-badges-v0181'
SUITES = ('smoke','ime','material','bridge-native','bridge-native-compact','bridge-web','devtools-native','devtools-headless')
REQUIRED = {
 'build-and-behavior': ('Run actions/checkout@v4','Run cargo xtask provenance','Run cargo fmt --all --check','Run cargo clippy --locked --workspace --all-targets --all-features -- -D warnings','Run cargo test --locked --workspace --all-features','Run cargo check --locked --target wasm32-unknown-unknown -p surface-showcase -p surface-material-gallery --all-features --lib','Run cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --all-features --lib --test consumer_contract','Run cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --no-default-features --lib --test consumer_contract'),
 'browser-e2e': ('Run actions/checkout@v4','Run surface-e2e','Run actions/upload-artifact@v4')}

def need(ok,msg):
 if not ok: raise ValueError(msg)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def data(p): return json.loads(p.read_text())
def write(p,value): p.write_text(json.dumps(value,indent=2,sort_keys=True,ensure_ascii=False)+'\n')
def gh(path): return json.loads(subprocess.check_output(['/opt/homebrew/bin/gh','api','--method','GET',f'repos/{REPO}/{path}']))
def get(path,out):
 with out.open('xb') as f: subprocess.run(['/opt/homebrew/bin/gh','api','--method','GET',f'repos/{REPO}/{path}'],stdout=f,check=True)
def config(path,expected):
 need(re.fullmatch('[0-9a-f]{64}',expected or '') and sha(path)==expected,'reviewed config SHA differs'); c=data(path)
 need(set(c)=={'pr_number','run_id','build_job_id','browser_job_id','checkout'} and c['pr_number']==257 and all(type(c[k]) is int and c[k]>0 for k in ('run_id','build_job_id','browser_job_id')) and isinstance(c['checkout'],str) and re.fullmatch('[0-9a-f]{40}',c['checkout']),'invalid reviewed main config')
 return c
def check_metadata(c,pr,commit,run,jobs,artifact):
 need(pr['number']==c['pr_number'] and pr['head']['sha']==HEAD and pr['head']['ref']==BRANCH and pr['base']['ref']=='main' and pr['head']['repo']['full_name']==pr['base']['repo']['full_name']==REPO and pr['merged'] is True and pr['merge_commit_sha']==c['checkout'] and pr['merged_at'],'merged PR source differs')
 need(commit['sha']==c['checkout'] and commit['tree']['sha']==TREE,'main checkout tree differs')
 need([p['sha'] for p in commit['parents']]==[BASE],'main merge commit must have only the exact reviewed base parent')
 need((run['id'],run['run_attempt'],run['head_sha'],run['event'],run['head_branch'],run['path'],run['status'],run['conclusion'])==(c['run_id'],1,c['checkout'],'push','main','.github/workflows/ci.yml','completed','success'),'main run differs or not green')
 entries={j['name']:j for j in jobs['jobs']};need(len(entries)==len(jobs['jobs'])==2 and set(entries)==set(REQUIRED),'job inventory differs')
 for name,key in [('build-and-behavior','build_job_id'),('browser-e2e','browser_job_id')]:
  j=entries[name];steps={s['name']:s for s in j['steps']};need((j['id'],j['run_id'],j['run_attempt'],j['head_sha'],j['status'],j['conclusion'])==(c[key],c['run_id'],1,c['checkout'],'completed','success') and all(k in steps and steps[k]['status']=='completed' and steps[k]['conclusion']=='success' for k in REQUIRED[name]),'job or required step differs')
 need(artifact['name']=='surface-e2e-artifacts' and not artifact['expired'] and artifact['workflow_run']['id']==c['run_id'] and artifact['workflow_run']['head_sha']==c['checkout'] and re.fullmatch('sha256:[0-9a-f]{64}',artifact['digest']) and artifact['size_in_bytes']>0,'artifact receipt differs')
 job=entries['browser-e2e'];created=datetime.fromisoformat(artifact['created_at'])
 need(datetime.fromisoformat(job['started_at']) <= created <= datetime.fromisoformat(job['completed_at']),'artifact timestamp differs')
def check_logs(c,build,browser):
 for log in (build,browser): need(re.findall(r'git log -1 --format=%H\r?\n\S+ ([0-9a-f]{40})',log)==[c['checkout']],'main checkout log differs')
 tests=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',build);need('provenance:' in build and tests and all(s=='ok' and f=='0' for s,_,f,_ in tests),'Rust results differ')
 starts=re.findall(r'^.*?Z case ([\w-]+) \.\.\.\s*$',browser,re.M);passed=re.findall(r'^.*?Z case ([\w-]+) \.\.\. ok \((\d+) steps, (\d+) checks,',browser,re.M);need(starts==[x[0] for x in passed]==list(SUITES),'suite order differs')
 cases={n:[int(s),int(k)] for n,s,k in passed};total=sum(v[1] for v in cases.values());need(cases['material'][0]==385 and [int(x) for x in re.findall(r'\[M(\d+)\]',browser)]==[x for x in range(1,387) if x!=23] and [int(x) for x in re.findall(r'\[I(\d+)\]',browser)]==list(range(1,21)),'ordered steps differ')
 need(re.findall(r'e2e result: (\d+) passed; (\d+) failed; (\d+) checks',browser)==[('8','0',str(total))] and 'xvfb-run -a' in browser and '--use-webgpu-adapter=swiftshader' in browser,'browser summary differs')
 versions=set(re.findall(r'\bbrowser: (Chrome/[0-9]+(?:\.[0-9]+){3})\b',browser));need(len(versions)==1,'browser identity differs')
 return {'rust_passed':sum(int(p) for _,p,_,_ in tests),'rust_ignored':sum(int(i) for _,_,_,i in tests),'cases':cases,'checks':total,'browser':next(iter(versions))}
def selected_names():
 return ['browser-material-command-menu.json','browser-material-vertical-menu.json','browser-material-choice-menu.json','browser-material-command-menu-submenus.json'] + ['material-command-menu-wide.png','material-command-menu-compact.png','material-command-menu-compact-footer.png','material-vertical-menu-standard.png','material-vertical-menu-vibrant.png','material-vertical-menu-dark-rtl.png','material-choice-menu-standard.png','material-choice-menu-vibrant.png','material-choice-menu-compact-dark-rtl.png','material-command-menu-submenu.png','material-command-menu-submenu-dark-rtl.png','browser-material-choice-menu-forced.json','material-choice-menu-forced-standard.png','material-choice-menu-forced-vibrant.png',
  'browser-material-divider-composition.json'] + [
  f"material-divider-composition-{profile}-{scene}.png"
  for profile in ("wide-light","compact-dark-rtl-200")
  for scene in ("before","forced","after","sheet")
 ] + ["browser-material.json", "material-typography-font-weight.json",
      "material-typography-font-weight-wide-light.png", "material-typography-font-weight-compact-dark.png",
      "browser-material-flexible-navigation-badges.json",
      "material-flexible-navigation-badges-wide-light-600.png",
      "material-flexible-navigation-badges-compact-dark-rtl-200.png",
      "material-flexible-navigation-badges-acknowledged.png"]
def verify_choice_images(folder, logs):
    from PIL import Image
    choice = data(folder / "browser-material-choice-menu.json")
    command = data(folder / "browser-material-command-menu.json")
    vertical = data(folder / "browser-material-vertical-menu.json")
    submenus = data(folder / "browser-material-command-menu-submenus.json")
    for report in (choice, command, vertical):
        need(report["browser"] == logs["browser"] and report["errors"] == [] and "failure" not in report, "typed report or page errors differ")
        need(report["adapter"] == {"isFallbackAdapter": True, "vendor": "google", "architecture": "swiftshader"}, "CI WebGPU adapter differs")
    need(submenus["browser"] == logs["browser"] and submenus["errors"] == [] and "failure" not in submenus, "submenu report differs")
    expected_initial = {
        "open": True,
        "sort": "menu-demo-choice-recent",
        "density": "menu-demo-choice-comfortable",
        "checked": ["menu-demo-choice-kind", "menu-demo-choice-locked"],
        "changes": 0,
        "focus": "menu-demo-choice-owner",
    }
    need(choice["standard"]["disabled_mouse"] == choice["standard"]["disabled"] == expected_initial, "M373 disabled pointer must preserve menu, focus, and choices")
    need(choice["vibrant"]["keyboard"]["changes"] == 3 and choice["vibrant"]["keyboard"]["checked"] == ["menu-demo-choice-kind", "menu-demo-choice-locked", "menu-demo-choice-size"], "M374 keyboard selection differs")
    need(choice["vibrant"]["mouse"]["changes"] == 4 and choice["vibrant"]["cancelled"]["changes"] == 4 and choice["vibrant"]["tapped"]["changes"] == 5 and choice["vibrant"]["tabbed"]["focus"] == "menu-demo-list", "M374 pointer, cancel, or Tab behavior differs")
    compact = choice["compact"]
    rtl = compact["paint"]
    expected_after = {
        "sort": "menu-demo-choice-name",
        "density": "menu-demo-choice-compact",
        "checked": ["menu-demo-choice-kind", "menu-demo-choice-locked"],
        "changes": 6,
    }
    need(compact["toggled"] == {**expected_after, "open": True, "focus": "menu-demo-choice-size"} and compact["dismissed"] == {**expected_after, "open": False, "focus": "menu-demo-opener"}, "M375 same-ID toggle or Escape focus differs")
    need(compact["scroll"][1] > compact["scroll"][0] and compact["full_name"] == "檔案大小與可用空間的詳細資料", "M375 overflow or full localized name differs")
    tokens = rtl["tokens"]
    need(rtl["id"] == "menu-demo-choice-size" and tokens["group"] == rtl["group_rgb"] == rtl["corner_rgb"] and tokens["selected_face"] == rtl["fill"] == rtl["inner_rgb"] and rtl["corners"] == [12, 12, 12, 12] and rtl["face_contrast"] >= 3 and rtl["mark_pixels"] > 8, "M375 selected leading-corner proof differs")
    probes = [
        ("material-choice-menu-standard.png", choice["standard"]["paint"]),
        ("material-choice-menu-vibrant.png", choice["vibrant"]["paint"]),
        ("material-choice-menu-compact-dark-rtl.png", rtl),
    ]
    records = {}
    for name, paint in probes:
        x, y, width, _ = paint["face"]
        with Image.open(folder / name) as image:
            need(image.format == "PNG" and image.width > 0 and image.height > 0, "invalid original PNG")
            need(image.size == ((640, 1048) if name.endswith("rtl.png") else (1920, 2328)), "choice screenshot dimensions differ")
            rgb = image.convert("RGB")
            # q77's browser verifier reads these points from the
            # screenshot, including the Canvas's 44 dp vertical origin.
            pixel_points = [
                ((x + width - 1, y + 1, paint["corner_rgb"]), "leading corner"),
                ((x + width - 6, y + 3, paint["inner_rgb"]), "inside corner"),
                ((x + width / 2, y + 4, paint["fill"]), "selected face"),
            ] if name.endswith("rtl.png") else [((x + width / 2, y + 4, paint["fill"]), "selected face")]
            checked = []
            for (sx, sy, expected), label in pixel_points:
                point = (int((sx) * 2), int((sy + 44) * 2))
                pixel = list(rgb.getpixel(point))
                need(pixel == expected, f"{name} {label} PNG pixel {pixel} differs from typed report {expected}")
                checked.append({"label": label, "canvas_point": [sx, sy], "rgb": pixel})
            size = [image.width, image.height]
        records[name] = {"sha256": sha(folder / name), "size": size, "samples": checked}
    return {
        "m373_disabled_mouse": choice["standard"]["disabled_mouse"],
        "m374_scroll": choice["compact"]["scroll"],
        "m375_rtl_leading_corner": {"id": rtl["id"], "group_rgb": rtl["group_rgb"], "corner_rgb": rtl["corner_rgb"], "inner_rgb": rtl["inner_rgb"], "selected_face_rgb": rtl["tokens"]["selected_face"], "focus_after_escape": compact["dismissed"]["focus"], "checked_after_escape": compact["dismissed"]["checked"]},
        "reports": {name: sha(folder / name) for name in ('browser-material-command-menu.json','browser-material-vertical-menu.json','browser-material-choice-menu.json','browser-material-command-menu-submenus.json')},
        "images": records,
        "submenus": verify_submenus(folder, logs),
    }


def verify_submenus(folder, logs):
 from PIL import Image
 path = folder / 'browser-material-command-menu-submenus.json'
 report = data(path)
 need(report['browser'] == logs['browser'] and report['errors'] == [] and report['steps'] == ['M376','M377','M378','M379'], 'M376–M379 report differs')
 keyboard = report['keyboard']; parent = keyboard['parent']
 properties = {item['name']:item['value']['value'] for item in parent['properties'] if 'value' in item.get('value',{})}
 need(keyboard['child_items']==2 and keyboard['keyboard']=='ArrowRight' and parent['role']['value']=='menuitem' and parent['name']['value']=='匯出選項' and properties.get('hasPopup')=='menu' and properties.get('expanded') is True, 'M376 submenu semantics differ')
 pointer=dict(report['pointer']); dismissal=dict(report['dismissal']); pointer_focus=pointer.pop('pointer_focus'); outside_focus=dismissal.pop('outside_focus')
 need(pointer=={'disabled_actions':0,'export_actions':1} and dismissal=={'escape_layers':2,'tab_target':'menu-demo-list','outside_action':0}, 'M377–M378 action or dismissal differs')
 need(set(pointer_focus)=={'open','disabled','return','reopen','dismiss'} and all(value in ('canvas','projected') for value in (*pointer_focus.values(),outside_focus)), 'submenu pointer focus left Surface')
 compact=report['compact']; need(compact['viewport']==[320,480] and compact['dark'] is True and compact['rtl'] is True, 'M379 compact profile differs')
 def bounds(rect, viewport):
  need(isinstance(rect,list) and len(rect)==4 and all(type(value) in (int,float) for value in rect), 'invalid submenu geometry')
  x,y,w,h=rect; need(w>0 and h>0 and 8<=x<x+w<=viewport[0]-8 and 8<=y<y+h<=viewport[1]-8, 'submenu escapes safe viewport'); return rect
 parent_rect=bounds(compact['menu'],(320,480)); child_rect=bounds(compact['submenu'],(320,480)); bounds(keyboard['menu'],(960,800)); bounds(keyboard['submenu'],(960,800))
 screenshots={}
 for name,size,scene in (('material-command-menu-submenu.png',(1920,1688),keyboard),('material-command-menu-submenu-dark-rtl.png',(640,1048),compact)):
  screenshot=folder/name
  with Image.open(screenshot) as source:
   need(source.format=='PNG' and source.size==size, 'submenu screenshot size differs'); image=source.convert('RGB')
  canvas=scene['canvas']; dpr=scene['device_pixel_ratio']; surface=scene['surface']; viewport=[320,480] if 'dark-rtl' in name else [960,800]
  need(isinstance(canvas,list) and len(canvas)==4 and canvas[2:]==viewport and dpr==2 and len(surface)==4 and all(type(v) is int and 0<=v<=255 for v in surface) and surface[3]==255,'invalid canvas or surface witness')
  menu,child,first=scene['menu'],scene['submenu'],scene['first']
  need(len(first)==4 and first[2]>0 and first[3]>0 and child[0]<=first[0] and child[1]<=first[1] and first[0]+first[2]<=child[0]+child[2] and first[1]+first[3]<=child[1]+child[3], 'first submenu row outside child panel')
  if 'dark-rtl' not in name: need(child[0]+child[2]<=menu[0] or child[0]>=menu[0]+menu[2] or child[1]+child[3]<=menu[1] or child[1]>=menu[1]+menu[3], 'wide child does not escape parent bounds')
  x,y,w,h=child; regions=((x+8,y+2,x+w-8,y+7),(x+3,y+10,x+7,y+h-3),(x+w-7,y+10,x+w-3,y+h-3)); matches=[]
  for left,top,right,bottom in regions:
   count=0
   for py in range(math.ceil((canvas[1]+top)*dpr),math.floor((canvas[1]+bottom)*dpr)):
    for px in range(math.ceil((canvas[0]+left)*dpr),math.floor((canvas[0]+right)*dpr)):
     need(0<=px<image.width and 0<=py<image.height,'submenu probe escapes screenshot'); rgb=image.getpixel((px,py))
     if all(abs(actual-expected)<=1 for actual,expected in zip(rgb,surface[:3])): count+=1
   matches.append(count)
  need(max(matches)>=16,'no submenu surface pixels found in original screenshot')
  screenshots[name]={'sha256':sha(screenshot),'size':list(size),'canvas':canvas,'child_bounds':child,'child_surface_rgb':surface[:3],'edge_probe_matches':matches}
 return {'sha256':sha(path),'browser':report['browser'],'compact_parent':parent_rect,'compact_child':child_rect,'screenshots':screenshots}


def pixels(folder,logs):
 inherited = verify_choice_images(folder,logs)
 root = str(Path(__file__).resolve().parent)
 sys.path.insert(0,root)
 try:
  reader=runpy.run_path(str(Path(root)/'browser-q78.py'))['verify_forced_menu']
  forced=reader(folder)
  need(forced['browser']==logs['browser'],'M380 Chrome identity differs')
  divider_reader=runpy.run_path(str(Path(root)/'browser-q79.py'))['verify_divider_compositions']
  divider=divider_reader(folder,hosted=True)
  need(divider['browser']==logs['browser'],'M381–M382 Chrome identity differs')
  typography_reader=runpy.run_path(str(Path(root)/'hosted-q80-candidate.py'))['verify_typography']
  typography=typography_reader(folder,logs)
  badge_reader=runpy.run_path(str(Path(root)/'browser-q81.py'))['verify_badges']
  badges=badge_reader(folder)
  need(data(folder/'browser-material-flexible-navigation-badges.json')['browser']==logs['browser'],'M385–M386 Chrome identity differs')
 finally:
  sys.path.remove(root)
 return {**inherited,'forced_choice':forced,'divider_composition':divider,'typography':typography,'navigation_badges':badges}
def collect(c,out,config_path):
 need(out.resolve().is_relative_to(Path('/tmp').resolve()) and not out.exists(),'use fresh /tmp output')
 pr=gh(f"pulls/{c['pr_number']}");commit=gh(f"git/commits/{c['checkout']}");run=gh(f"actions/runs/{c['run_id']}/attempts/1");jobs=gh(f"actions/runs/{c['run_id']}/attempts/1/jobs?per_page=100");listing=gh(f"actions/runs/{c['run_id']}/artifacts?per_page=100");matches=[a for a in listing['artifacts'] if a['name']=='surface-e2e-artifacts'];need(len(matches)==1,'wrong artifact inventory');artifact=matches[0];check_metadata(c,pr,commit,run,jobs,artifact)
 out.mkdir(mode=0o700)
 shutil.copyfile(config_path,out/'config.json')
 for name,value in [('pr',pr),('commit',commit),('run',run),('jobs',jobs),('artifact',artifact)]:write(out/(name+'.json'),value)
 for name,key in [('build','build_job_id'),('browser','browser_job_id')]:get(f"actions/jobs/{c[key]}/logs",out/(name+'.log'))
 logs=check_logs(c,(out/'build.log').read_text(),(out/'browser.log').read_text());(out/'selected').mkdir()
 with tempfile.TemporaryDirectory(prefix='q81-original-main-zip-',dir='/tmp') as tmp:
  archive=Path(tmp)/'original.zip';get(f"actions/artifacts/{artifact['id']}/zip",archive);need(sha(archive)==artifact['digest'][7:] and archive.stat().st_size==artifact['size_in_bytes'],'original ZIP digest or size differs')
  with ZipFile(archive) as z:
   selected={}
   for e in z.infolist():
    p=PurePosixPath(e.filename);name=p.name
    if name in selected_names():
     need(not p.is_absolute() and '..' not in p.parts and name not in selected and not e.is_dir() and 0<e.file_size<20_000_000,'unsafe ZIP member');selected[name]=e
   need(set(selected)==set(selected_names()),'selected ZIP inventory differs')
   for n,e in selected.items():(out/'selected'/n).write_bytes(z.read(e))
 result=pixels(out/'selected',logs);write(out/'verified.json',{'scope':'original ZIP verified at collection; ZIP omitted from portable subset','zip_sha256':artifact['digest'],'logs':logs,'navigation':result})
 for n in ('hosted-main.py','browser-q78.py','browser-q79.py','browser-q80.py','browser-q81.py','hosted-q80-candidate.py','evidence_common.py','README.md'):shutil.copy2(ROOT/n,out/n)
 (out/'SHA256SUMS').write_text(''.join(f'{sha(f)}  {f.relative_to(out).as_posix()}\n' for f in sorted(out.rglob('*')) if f.is_file()))
 return {'package':str(out),'manifest_sha256':sha(out/'SHA256SUMS'),'zip_sha256':artifact['digest']}
def verify(root,manifest,config_sha):
 need(sha(root/'SHA256SUMS')==manifest,'package seal differs');entries={}
 for line in (root/'SHA256SUMS').read_text().splitlines():
  h,n=line.split('  ',1);p=PurePosixPath(n);need(re.fullmatch('[0-9a-f]{64}',h) and not p.is_absolute() and '..' not in p.parts and n not in entries,'invalid manifest');entries[n]=h
 actual={p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file() and p!=root/'SHA256SUMS'};need(actual==set(entries) and all(not (root/n).is_symlink() and sha(root/n)==h for n,h in entries.items()),'package inventory differs')
 c=config(root/'config.json',config_sha);check_metadata(c,*(data(root/(n+'.json')) for n in ('pr','commit','run','jobs','artifact')));logs=check_logs(c,(root/'build.log').read_text(),(root/'browser.log').read_text());need(set(p.name for p in (root/'selected').iterdir())==set(selected_names()),'selected inventory differs');result=pixels(root/'selected',logs);receipt=data(root/'verified.json');need(receipt=={'scope':'original ZIP verified at collection; ZIP omitted from portable subset','zip_sha256':data(root/'artifact.json')['digest'],'logs':logs,'navigation':result},'receipt differs');return receipt
if __name__=='__main__':
 p=argparse.ArgumentParser();g=p.add_mutually_exclusive_group(required=True);g.add_argument('--collect',type=Path);g.add_argument('--verify',type=Path);g.add_argument('--preflight',action='store_true');p.add_argument('--config',type=Path);p.add_argument('--config-sha');p.add_argument('--manifest-sha');a=p.parse_args()
 if a.preflight: result={'mode':'static-only','repo':REPO,'pr_number':257,'pr_head':HEAD,'reviewed_main_parent':BASE,'expected_tree':TREE,'expected_branch':BRANCH,'material_steps':385,'material_step_range':'M1–M386 except M23','main_commit':'pending exact post-merge pin','original_run_id':'pending first main push','build_job_id':'pending exact run receipt','browser_job_id':'pending exact run receipt','network':'not used'}
 elif a.collect:need(a.config is not None,'config required');result=collect(config(a.config,a.config_sha),a.collect,a.config)
 else:need(a.manifest_sha is not None,'manifest SHA required');result=verify(a.verify.resolve(),a.manifest_sha,a.config_sha)
 print(json.dumps(result,indent=2,ensure_ascii=False))
