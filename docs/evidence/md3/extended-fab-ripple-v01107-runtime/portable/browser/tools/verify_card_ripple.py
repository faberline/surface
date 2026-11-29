"""Independently read original Card ripple PNGs and typed probes."""
import math
from pathlib import Path
from PIL import Image
from evidence_common import data, digest, require

REPORT = 'browser-material-card-ripple.json'

def numbers(value, count, name):
    require(isinstance(value,list) and len(value)==count and all(type(x) in (int,float) and math.isfinite(x) for x in value),f'invalid {name}')
    return value

def rgb(value):
    require(isinstance(value,list) and len(value)==3 and all(type(x) is int and 0<=x<=255 for x in value),'invalid RGB')
    return value

def delta(a,b): return sum(abs(x-y) for x,y in zip(a,b,strict=True))

def verify_card_ripple(artifacts,browser):
    artifacts=Path(artifacts); report_path=artifacts/REPORT; report=data(report_path)
    require(report['browser']==browser and report['steps']==['M421','M422'] and report['errors']==[],'Card ripple report identity differs')
    results={}
    for key,profile,width,height,reduced in (('wide','wide-light',960,760,False),('compact','compact-dark-rtl-200',320,960,True)):
        case=report[key]; require(case['profile']==profile and case['reduced_motion'] is reduced and case['early_ms']==(0 if reduced else 46) and case['held_ms']==300,'profile, policy or clock differs')
        require(type(case['activations_before']) is int and case['activations_after']==case['activations_before']+1,'Card activation receipt differs')
        canvas=numbers(case['canvas'],4,'canvas'); scale=case['dpr']; card=numbers(case['card'],4,'card')
        require(type(scale) in (int,float) and math.isfinite(scale) and 0<scale<=4 and canvas[0]==0 and canvas[1]>=0 and canvas[2:]==[width,height] and card[2]>16 and card[3]>24,'canvas or card bounds differ')
        x,y,w,h=card; expected_points=([x+8,y+h/2],[x+w-8,y+h/2],[x+1,y+1])
        points=[numbers(case[k],2,k) for k in ('near','far','corner')]
        require(all(abs(a-b)<1e-5 for got,expected in zip(points,expected_points,strict=True) for a,b in zip(got,expected,strict=True)),'probe positions differ')
        names=[f'material-card-ripple-{profile}-{phase}.png' for phase in ('baseline','early','held')]
        require(case['images']==names,'original image names differ')
        values=[]; hashes={}
        for phase,name in zip(('baseline','early','held'),names,strict=True):
            file=artifacts/name
            with Image.open(file) as raw:
                require(raw.format=='PNG' and abs(raw.width-(canvas[0]+canvas[2])*scale)<1 and abs(raw.height-(canvas[1]+canvas[3])*scale)<1,'original PNG bounds differ')
                im=raw.convert('RGB'); samples=[]
                for px,py in points:
                    require(0<=px<canvas[2] and 0<=py<canvas[3],'probe outside canvas')
                    p=(math.floor((canvas[0]+px)*scale),math.floor((canvas[1]+py)*scale)); samples.append(list(im.getpixel(p)))
            require(samples==[rgb(c) for c in case[phase]],f'{profile} {phase} original PNG samples differ')
            values.append(samples); hashes[name]=digest(file)
        base,early,held=values
        require(delta(early[0],base[0])>=5 and delta(held[1],base[1])>=5 and delta(early[2],base[2])<=4 and delta(held[2],base[2])<=4,'Card ripple boundary pixels differ')
        if reduced: require(delta(early[1],base[1])>=5 and early==held,'reduced motion changed while held')
        else: require(delta(early[1],base[1])<=4 and delta(early[1],held[1])>=5,'far area changed before wave reached it')
        results[key]={'canvas':canvas,'dpr':scale,'samples':values,'originals':hashes}
    return {'report_sha256':digest(report_path),'profiles':results}
