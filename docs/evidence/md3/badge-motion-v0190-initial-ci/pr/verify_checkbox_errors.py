"""Independently decode the original M395/M396 Checkbox Error PNGs."""
import math
from pathlib import Path
from evidence_common import data, digest, require
from verify_checkbox_contrast import image, rgb, rect, ax_property

REPORT='browser-material-checkbox-error-variants.json'
IDS=('checkbox-error-unchecked','checkbox-error-checked','checkbox-error-mixed')
NAMES=('未選取錯誤','已選取錯誤','部分選取錯誤')
HINTS=('請確認未選取項目。','請確認已選取項目。','請確認部分選取項目。')

def inside(outer,inner):
    return inner[0]>=outer[0]-0.1 and inner[1]>=outer[1]-0.1 and inner[0]+inner[2]<=outer[0]+outer[2]+0.1 and inner[1]+inner[3]<=outer[1]+outer[3]+0.1

def verify_checkbox_errors(artifacts,browser):
    artifacts=Path(artifacts); path=artifacts/REPORT; report=data(path)
    require(report['browser']==browser and report['steps']==['M395','M396'] and report['errors']==[],'Checkbox Error report differs')
    results={}
    for key,profile,width,height in (('light','wide-light',960,800),('dark','compact-dark-rtl-200',320,960)):
        proof=report[key]; require(proof['profile']==profile and proof['capture']==f'material-checkbox-errors-{profile}.png','profile or capture differs')
        require(proof['after_space']==['checked','checked','mixed'],'Space transition differs')
        color=tuple(rgb(proof['error'],'Error')); on_error=tuple(rgb(proof['on_error'],'On Error'))
        require(color!=on_error,'Error and On Error colors match')
        png=artifacts/proof['capture']; im=image(png)
        canvas=rect(proof['canvas'],'measured canvas'); scale=proof['dpr']
        require(type(scale) in (int,float) and math.isfinite(scale) and 0 < scale <= 4,
                'invalid measured device pixel ratio')
        require(canvas[0] == 0 and canvas[1] >= 0 and canvas[2:] == [width,height]
                and abs(im.width - (canvas[0]+canvas[2])*scale) < 1
                and abs(im.height - (canvas[1]+canvas[3])*scale) < 1,
                'measured canvas does not match screenshot bounds')
        records=[]
        require(len(proof['rows'])==3,'three Checkbox Error rows required')
        for index,row in enumerate(proof['rows']):
            require(row['id']==IDS[index],'Checkbox Error row order differs')
            geom=row['layout']; art=rect(geom['art'],'art'); hit=rect(geom['row'],'target'); label=rect(geom['label'],'label'); ring=rect(geom['ring'],'ring')
            require(art[2:]==[18,18] and geom['mark']==art and hit[2]>=48 and hit[3]>=48 and inside(hit,label) and inside(hit,ring) and inside([0,0,canvas[2],canvas[3]],art),'Checkbox Error geometry differs')
            node=row['node']; require(node['role']['value']=='checkbox' and node['name']['value']==NAMES[index] and node['description']['value']==HINTS[index], 'Checkbox Error AX identity differs')
            require(ax_property(node,'checked')==('false','true','mixed')[index] and ax_property(node,'invalid') in (True,'true') and ax_property(node,'disabled') not in (True,'true'),'Checkbox Error AX state differs')
            x,y,w,h=art; edges=[math.floor(v*scale+0.5) for v in (canvas[0]+x,canvas[1]+y,canvas[0]+x+w,canvas[1]+y+h)]; require(0<=edges[0]<edges[2]<=im.width and 0<=edges[1]<edges[3]<=im.height,'art outside screenshot')
            pixels=list(im.crop(edges).getdata()); fill=sum(p==color for p in pixels); mark=sum(p==on_error for p in pixels)
            require(fill==row['error_pixels'] and mark==row['on_error_pixels'] and fill>20 and (index==0 or mark>5),'original PNG Error or On Error pixels differ')
            if index==0:
                px=math.floor((canvas[0]+x+w/2)*scale); py=lambda offset:math.floor((canvas[1]+y+offset)*scale)
                require(im.getpixel((px,py(.5)))==color and im.getpixel((px,py(1.5)))==color and im.getpixel((px,py(2.5)))!=color,'unchecked outline is not 2 dp')
            records.append({'id':IDS[index],'error_pixels':fill,'on_error_pixels':mark})
        results[key]={'png':png.name,'sha256':digest(png),'canvas':canvas,'dpr':scale,'rows':records}
    return {'report_sha256':digest(path),'profiles':results}
