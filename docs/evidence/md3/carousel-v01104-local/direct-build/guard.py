#!/usr/bin/env python3
import argparse, hashlib, json, subprocess, sys, time
from pathlib import Path
from window_check import onscreen_windows
p=argparse.ArgumentParser(); p.add_argument('--binary',required=True,type=Path); p.add_argument('--sha256',required=True); p.add_argument('--out',required=True,type=Path); a=p.parse_args()
binary=a.binary.resolve(strict=True); out=a.out.resolve(); result=out.parent/(out.name+'-guard.json'); log=out.parent/(out.name+'-guard.log')
if out.exists() or result.exists() or log.exists(): raise RuntimeError('output already exists')
if hashlib.sha256(binary.read_bytes()).hexdigest()!=a.sha256: raise RuntimeError('binary hash differs')
proc=subprocess.Popen([str(binary),str(out)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
samples=[]; errors=[]
while proc.poll() is None:
    try: samples.append(onscreen_windows(proc.pid))
    except Exception as e: errors.append(str(e)); proc.terminate(); break
    time.sleep(.01)
output=proc.communicate()[0]; log.write_text(output); result.write_text(json.dumps({'binary_sha256':a.sha256,'status':proc.returncode,'samples':samples,'errors':errors},indent=2)+'\n')
if proc.returncode or not samples or any(samples) or errors: sys.exit(1)
