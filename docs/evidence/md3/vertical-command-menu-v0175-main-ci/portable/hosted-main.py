#!/usr/bin/env python3
"""Read-only collection and sealed offline readback for one exact q75 main push."""
import argparse, hashlib, json, re, runpy, shutil, subprocess, sys, tempfile
from pathlib import Path, PurePosixPath
from zipfile import ZipFile
from datetime import datetime

ROOT = Path(__file__).resolve().parent
REPO = 'faberline/surface'
HEAD = '50340ea6a3eac988f6c2b0833cbcf3ce8e82f845'
BASE = '84e4193e2ed5782779dc7e71b328edc47a02329a'
TREE = 'a47ceb4426cd8bc6eb02f1792748fdced9524793'
BRANCH = 'codex/md3-vertical-command-menu-v0175'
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
 need(set(c)=={'pr_number','run_id','build_job_id','browser_job_id','checkout'} and c['pr_number']==251 and all(type(c[k]) is int and c[k]>0 for k in ('run_id','build_job_id','browser_job_id')) and isinstance(c['checkout'],str) and re.fullmatch('[0-9a-f]{40}',c['checkout']),'invalid reviewed main config')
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
 cases={n:[int(s),int(k)] for n,s,k in passed};total=sum(v[1] for v in cases.values());need(cases['material'][0]==371 and [int(x) for x in re.findall(r'\[M(\d+)\]',browser)]==[x for x in range(1,373) if x!=23] and [int(x) for x in re.findall(r'\[I(\d+)\]',browser)]==list(range(1,21)),'ordered steps differ')
 need(re.findall(r'e2e result: (\d+) passed; (\d+) failed; (\d+) checks',browser)==[('8','0',str(total))] and 'xvfb-run -a' in browser and '--use-webgpu-adapter=swiftshader' in browser,'browser summary differs')
 versions=set(re.findall(r'\bbrowser: (Chrome/[0-9]+(?:\.[0-9]+){3})\b',browser));need(len(versions)==1,'browser identity differs')
 return {'rust_passed':sum(int(p) for _,p,_,_ in tests),'rust_ignored':sum(int(i) for _,_,_,i in tests),'cases':cases,'checks':total,'browser':next(iter(versions))}
def selected_names():
 return ['browser-material-command-menu.json','browser-material-vertical-menu.json']+[f'material-vertical-menu-{tag}.png' for tag in ('standard','vibrant','dark-rtl')]
def pixels(folder, logs):
 from PIL import Image
 import math
 command=data(folder/'browser-material-command-menu.json'); vertical=data(folder/'browser-material-vertical-menu.json')
 for report in (command,vertical):
  need(report['browser']==logs['browser'] and report['adapter']=={'vendor':'google','architecture':'swiftshader','isFallbackAdapter':True} and report['errors']==[] and 'failure' not in report,'adapter or report differs')
 need(command['keyboard']['disabled_focus'] is True and command['dismissal']['outside_action_suppressed'] is True,'disabled keyboard or outside guard differs')
 pointer=vertical['vibrant']['pointer_command']; overflow=vertical['overflow']
 need(pointer['after_count']==pointer['before_count']+1 and pointer['focus']=='menu-demo-opener' and vertical['vibrant']['reopen_focus']=='menu-demo-inbox','pointer and focus differ')
 need(overflow['scroll'][1]>overflow['scroll'][0] and overflow['restored_scroll']==0,'scroll differs')
 files={}
 for name,record,rtl in [('material-vertical-menu-standard.png',vertical['standard']['paint'],False),('material-vertical-menu-vibrant.png',vertical['vibrant'],False),('material-vertical-menu-dark-rtl.png',overflow['paint'],True)]:
  p=folder/name;x,y,w,h=record['group']
  with Image.open(p) as png:
   need(png.format=='PNG' and png.width>0 and png.height>0,'bad PNG'); pixel=list(png.convert('RGB').getpixel((math.floor((x+(w-2 if rtl else 2))*2),math.floor((y+h/2+44)*2))));size=list(png.size)
  need(pixel==record['color'],'PNG pixel disagrees with report');files[name]={'sha256':sha(p),'size':size,'group_rgb':pixel}
 return {'adapter':vertical['adapter'],'disabled_focus':True,'pointer_command':pointer,'scroll':overflow['scroll'],'pngs':files,'command_report_sha256':sha(folder/'browser-material-command-menu.json'),'vertical_report_sha256':sha(folder/'browser-material-vertical-menu.json')}
def collect(c,out,config_path):
 need(out.resolve().is_relative_to(Path('/tmp').resolve()) and not out.exists(),'use fresh /tmp output')
 pr=gh(f"pulls/{c['pr_number']}");commit=gh(f"git/commits/{c['checkout']}");run=gh(f"actions/runs/{c['run_id']}/attempts/1");jobs=gh(f"actions/runs/{c['run_id']}/attempts/1/jobs?per_page=100");listing=gh(f"actions/runs/{c['run_id']}/artifacts?per_page=100");matches=[a for a in listing['artifacts'] if a['name']=='surface-e2e-artifacts'];need(len(matches)==1,'wrong artifact inventory');artifact=matches[0];check_metadata(c,pr,commit,run,jobs,artifact)
 out.mkdir(mode=0o700)
 shutil.copyfile(config_path,out/'config.json')
 for name,value in [('pr',pr),('commit',commit),('run',run),('jobs',jobs),('artifact',artifact)]:write(out/(name+'.json'),value)
 for name,key in [('build','build_job_id'),('browser','browser_job_id')]:get(f"actions/jobs/{c[key]}/logs",out/(name+'.log'))
 logs=check_logs(c,(out/'build.log').read_text(),(out/'browser.log').read_text());(out/'selected').mkdir()
 with tempfile.TemporaryDirectory(prefix='q75-original-main-zip-',dir='/tmp') as tmp:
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
 for n in ('hosted-main.py','README.md'):shutil.copy2(ROOT/n,out/n)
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
 if a.preflight: result={'mode':'static-only','repo':REPO,'pr_number':251,'pr_head':HEAD,'reviewed_main_parent':BASE,'expected_tree':TREE,'expected_branch':BRANCH,'main_commit':'pending human-reviewed input','original_run_id':'pending original main push','build_job_id':'pending exact job receipt','browser_job_id':'pending exact job receipt','network':'not used'}
 elif a.collect:need(a.config is not None,'config required');result=collect(config(a.config,a.config_sha),a.collect,a.config)
 else:need(a.manifest_sha is not None,'manifest SHA required');result=verify(a.verify.resolve(),a.manifest_sha,a.config_sha)
 print(json.dumps(result,indent=2,ensure_ascii=False))
