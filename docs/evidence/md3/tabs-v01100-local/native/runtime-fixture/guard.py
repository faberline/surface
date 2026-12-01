import json, subprocess, sys, time
from pathlib import Path
from window_check import onscreen_windows
root=Path(__file__).resolve().parent
out=root/'run-01'
if out.exists(): raise RuntimeError('output exists')
p=subprocess.Popen(['/tmp/cargo-target/surface-tabs-v01100-candidate-prepare/debug/tabs-contrast-native-fixture',str(out)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
samples=[]; errors=[]
while p.poll() is None:
    try: samples.append(onscreen_windows(p.pid))
    except Exception as error: errors.append(str(error)); p.terminate(); break
    time.sleep(.01)
log=p.communicate()[0]
(root/'guard-log.txt').write_text(log)
(root/'guard-result.json').write_text(json.dumps({'status':p.returncode,'samples':samples,'errors':errors},indent=2)+'\n')
print(json.dumps({'status':p.returncode,'samples':len(samples),'visible':sum(samples),'errors':errors}))
if p.returncode or not samples or any(samples) or errors: sys.exit(1)
