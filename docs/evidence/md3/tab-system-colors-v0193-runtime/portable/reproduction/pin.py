#!/usr/bin/env python3
"""Create fresh q93 Browser/native configs after exact stock completes."""
import argparse,hashlib,json,re,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parent

def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
 p=argparse.ArgumentParser();p.add_argument('--check-source-only',action='store_true');p.add_argument('--browser',type=Path);p.add_argument('--native',type=Path);a=p.parse_args();pins=json.loads((ROOT/'pins.json').read_text());s=Path(pins['source']);m=ROOT/'source-q93-r1.sha256'
 def git(*x):return subprocess.check_output(['git','-C',str(s),*x],text=True).strip()
 assert git('rev-parse','HEAD','HEAD^{tree}','HEAD^').splitlines()==[pins['head'],pins['tree'],pins['parent']] and not git('--no-optional-locks','status','--porcelain','--untracked-files=all'),'source identity/status differs'
 assert sha(m)==pins['source_sha256'];rows=m.read_text().splitlines();names=git('ls-files').splitlines();assert len(rows)==pins['source_files']==len(names)
 for row,name in zip(rows,names):
  match=re.fullmatch(r'([0-9a-f]{64})  (.+)',row);assert match and match[2]==name and (s/name).is_file() and not (s/name).is_symlink() and sha(s/name)==match[1]
 if a.check_source_only:print('source pins pass; no runtime ran');return
 assert a.browser and a.native,'provide both fresh configs';build=ROOT/'build-r1';assert (build/'BUILD-COMPLETE').read_text().splitlines()==[pins['tree'],pins['source_sha256']]
 stock=build/'stock.sha256';runner=build/'stock/debug/surface-e2e';native=build/'native/SHA256SUMS';common={'source':str(s),'source_commit':pins['head'],'source_tree':pins['tree'],'source_files':pins['source_files']}
 browser={**common,'source_manifest':str(m),'source_sha256':pins['source_sha256'],'build_root':str(build),'build_manifest':str(stock),'build_sha256':sha(stock),'build_files':len(stock.read_text().splitlines()),'runner':str(runner),'runner_sha256':sha(runner),'web_root':str(build/'stock/web/release')}
 native_config={**common,'binary_manifest':str(native),'binary_sha256':sha(native)}
 for path,value in ((a.browser,browser),(a.native,native_config)):
  path=path.resolve();assert path.is_relative_to(ROOT) and not path.exists();path.write_text(json.dumps(value,indent=2,sort_keys=True)+'\n');print(sha(path),path)
if __name__=='__main__':main()
