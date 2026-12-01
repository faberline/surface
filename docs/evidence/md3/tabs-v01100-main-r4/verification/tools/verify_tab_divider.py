"""Read M421 Tab divider and focus pixels from original PNGs offline."""
import argparse,json,math
from pathlib import Path
from common import need,read,digest,rect,color,contained,image,browser_identity

def verify_tab_divider(artifacts,browser=None):
    root=Path(artifacts); path=root/'material-tabs-divider.json'; report=read(path)
    need(browser_identity(report.get('browser')) and (browser is None or browser==report['browser']) and report['steps']==['M421'] and report['errors']==[],'Browser, step or errors differ')
    result={}
    for profile in ('light','dark'):
        row=report[profile]; name='material-tabs-divider-'+profile+'.png'; canvas=rect(row['canvas'])
        need(row['capture']=='divider-'+profile and row['dpr']==2 and canvas[2:]==[960,800],'capture, canvas or scale differs')
        bars=[rect(x) for x in row['bars']]; need(len(bars)==2,'strip inventory differs')
        primary=color(row['outline_variant']); surface=color(row['surface_variant'])
        if profile=='light': need(primary!=surface,'light palette roles do not differ')
        samples=row['divider_samples']; need(len(samples)==2,'divider samples missing')
        img=image(root/name,(1920,1688)); points=[]
        for strip,item in zip(bars,samples):
            bounds=rect(item['rect']); point=item['point']
            need(abs(bounds[2]-strip[2])<=.75 and abs(bounds[3]-1)<=.75,'divider geometry differs')
            need(isinstance(point,list) and len(point)==2 and all(type(x) in (int,float) and math.isfinite(x) for x in point) and bounds[0]-.75<=point[0]<=bounds[0]+bounds[2]+.75 and abs(point[1]-(bounds[1]+.5))<=.01,'divider probe differs')
            x=math.floor((canvas[0]+point[0])*2); y=math.floor((canvas[1]+point[1])*2)
            need(0<=x<img.width and 0<=y<img.height and img.getpixel((x,y))==primary,'divider original pixel differs'); points.append([x,y])
        cell=rect(row['cells'][0]); focus_point=[cell[0]+12.,cell[1]+1.5]; background_point=[cell[0]+12.,cell[1]+8.]
        fx=math.floor((canvas[0]+focus_point[0])*2); fy=math.floor((canvas[1]+focus_point[1])*2)
        bx=math.floor((canvas[0]+background_point[0])*2); by=math.floor((canvas[1]+background_point[1])*2)
        need(all(0<=v<limit for v,limit in ((fx,img.width),(fy,img.height),(bx,img.width),(by,img.height))),'focus probes leave screenshot')
        focus_pixel=img.getpixel((fx,fy)); background_pixel=img.getpixel((bx,by))
        # The source test samples the same point on its fresh light-theme
        # focus-ring bounds. The ring is an absolute zero-inset sibling of
        # the tab, so the tab cell bounds reproduce that point in the report.
        if profile=='light':
            need(focus_pixel!=background_pixel,'keyboard focus PNG does not show an exterior focus stroke')
            focus_state='visible'
        else:
            need(focus_pixel==background_pixel,'dark re-theme left a focus stroke on the Tab')
            focus_state='cleared-on-tab-after-theme-click'
        result[profile]={'png_sha256':digest(root/name),'probes':points,'outline_variant':list(primary),
            'focus_probe':{'point':focus_point,'pixel':list(focus_pixel),'background_point':background_point,
                           'background_pixel':list(background_pixel),'state':focus_state}}
    return {'browser':report['browser'],'report_sha256':digest(path),'frames':result,'scope':'Offline divider samples in both themes and focus-stroke pixel readback for the keyboard-focused light Tab; dark capture confirms that Tab is no longer ringed after the theme click.'}
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__); p.add_argument('artifacts',type=Path); p.add_argument('--browser'); a=p.parse_args(); print(json.dumps(verify_tab_divider(a.artifacts,a.browser),indent=2))
