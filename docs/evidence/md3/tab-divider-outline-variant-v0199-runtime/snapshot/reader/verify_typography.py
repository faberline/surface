"""Read q99 M383/M384 Regular and Bold report and original PNG pixels offline."""
import argparse,json
from pathlib import Path
from common import need,read,digest,rect,color,contained,image,crop_box,browser_identity

def verify_typography(artifacts,browser=None):
    need(browser is None or browser_identity(browser), "invalid Browser identity")
    root=Path(artifacts); report_path=root/'material-typography-font-weight.json'; report=read(report_path)
    need(set(report)=={'light','dark'},'typography profiles differ'); result={}
    for key,name,canvas_size,png_size in [('light','material-typography-font-weight-wide-light.png',(960,800),(1920,1688)),('dark','material-typography-font-weight-compact-dark.png',(320,720),(640,1528))]:
        row=report[key]; need(set(row)=={'canvas','card','device_pixel_ratio','regular','bold','screenshot'},'q99 profile shape differs'); canvas=rect(row['canvas']); card=rect(row['card'])
        need(row['screenshot']==name and row['device_pixel_ratio']==2 and tuple(canvas[2:])==canvas_size and contained([0,0,*canvas_size],card),'canvas or card differs')
        img=image(root/name,png_size); previous=11; counts={}; first_color=None
        for weight,label in [(400,'regular'),(700,'bold')]:
            item=row[label]; bounds=rect(item['bounds']); rgb=color(item['foreground']); first_color=rgb if first_color is None else first_color
            need(item['weight']==weight and item['font_size']==16 and item['line_height']==24 and rgb==first_color and contained(card,bounds),'typography metrics differ')
            box=crop_box(canvas,bounds,png_size); pixels=img.crop(box).getdata()
            count=sum(all(abs(a-b)<=8 for a,b in zip(p,rgb)) for p in pixels)
            need(type(item['ink_pixels']) is int and count==item['ink_pixels'] and count>previous,'typography original ink differs'); previous=count; counts[label]=count
        result[key]={'png_sha256':digest(root/name),'ink_pixels':counts}
    return {'report_sha256':digest(report_path),'frames':result,'scope':'Offline PNG and report checks; face identity, exact text and browser errors require live evidence.'}
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__); p.add_argument('artifacts',type=Path); a=p.parse_args(); print(json.dumps(verify_typography(a.artifacts),indent=2))
