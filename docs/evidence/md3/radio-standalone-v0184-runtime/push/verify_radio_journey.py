from pathlib import Path
from PIL import Image
from evidence_common import data, digest, require

def verify_radio_journey(folder, browser):
    folder = Path(folder)
    path = folder / 'browser-material-radio.json'
    r = data(path)
    require(r['browser'] == browser and r['errors'] == [], 'Radio report differs')
    a = r['accessibility']; group = a['accessibility']['group']; nodes = a['accessibility']['nodes']
    require(group['role']['value'] == 'radiogroup' and group['name']['value'] == '通知頻率' and len(nodes) == 4, 'group semantics differ')
    require(all(n['role']['value'] == 'radio' and n['parentId'] == group['nodeId'] for n in nodes), 'radio hierarchy differs')
    require([n['name']['value'] for n in nodes] == ['每天', '即時通知', '每週一通知', '每月'], 'radio names differ')
    require(a['tab_order'][-2:] == ['radio-demo-weekly','radio-demo-clear'] and a['reverse_tab'] == 'radio-demo-weekly', 'Tab order differs')
    k=r['keyboard']; require(len(k['arrows']) == 5 and all(x['state']['selected'] == x['target'] for x in k['arrows']), 'arrow selection differs')
    require(k['cleared']['selected'] is None and k['empty_entry'] == {'forward':'radio-demo-daily','reverse':'radio-demo-monthly'}, 'empty group entry differs')
    p=r['pointer']; require(p['label']['state']['selected']=='radio-demo-weekly' and p['whole_row']['state']['selected']=='radio-demo-monthly' and p['disabled']['state']['requests']==p['whole_row']['state']['requests'], 'pointer selection differs')
    c=r['compact']; require(c['dark'] and c['state']['rtl'] and c['state']['text_scale']==2.0 and c['focus_restored']=='radio-demo-show', 'compact state differs')
    files={}
    for profile,layout in ((a,a['layouts'][2]),(c,c['layout'])):
        x,y,w,h=layout['dot']; require(w>0 and h>0, 'missing selected dot')
        image_path=folder/profile['capture']
        with Image.open(image_path) as im:
            require(im.format=='PNG', 'bad PNG'); rgb=list(im.convert('RGB').getpixel((int((x+w/2)*2),int((y+h/2+44)*2)))); size=list(im.size)
        require(rgb==profile['paint']['dot'], 'selected dot pixels differ')
        files[image_path.name]={'size':size,'sha256':digest(image_path),'dot_rgb':rgb}
    return {'report_sha256':digest(path),'images':files,'disabled_request_count':p['disabled']['state']['requests']}
