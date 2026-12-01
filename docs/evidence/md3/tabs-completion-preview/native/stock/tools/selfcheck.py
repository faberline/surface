"""Synthetic endpoint validation; no application is launched."""
from tabs_native import ACTIVITY,LOCK,OVERVIEW,PRIMARY,PROFILES,SECONDARY,UNREAD,state
def frame(profile,phase):
    w,h=PROFILES[profile]; compact=profile=='compact-dark-rtl-200'; selected=phase=='activity-selected'
    def box(x): return {'bounds':{'x':x,'y':0,'width':48,'height':48}}
    nodes=[{'stable_id':'tabs-demo-'+x,'selected':compact} for x in ('theme','rtl','large')]
    nodes += [{'stable_id':'tabs-demo-automatic','selected':False},{'stable_id':PRIMARY,'role':'TabList','name':'工作區頁籤'},{'stable_id':SECONDARY,'role':'TabList','name':'訊息頁籤'},{'stable_id':LOCK,'disabled':True},{'stable_id':UNREAD,'selected':True},{'stable_id':OVERVIEW,'selected':not selected,'tab_controls':'tabs-demo-overview-panel'},{'stable_id':ACTIVITY,'selected':selected,'tab_controls':'tabs-demo-activity-panel'},{'stable_id':'tabs-demo-activity-panel' if selected else 'tabs-demo-overview-panel'}]
    boxes=[box(0) for _ in nodes]; boxes[8]=box(200 if compact else 0); boxes[9]=box(0 if compact else 200)
    return {'dom':{'nodes':nodes},'layout':{'viewport':{'width':w,'height':h},'nodes':boxes},'interaction':{'focused':OVERVIEW if phase=='initial' else ACTIVITY}}
for profile in PROFILES:
    for phase in ('initial','focused-unselected','activity-selected'): state(frame(profile,phase),profile,phase)
bad=frame('wide-light','focused-unselected'); bad['dom']['nodes'][9]['selected']=True
try: state(bad,'wide-light','focused-unselected')
except RuntimeError: pass
else: raise AssertionError('premature selection accepted')
print('Synthetic endpoint and rejection checks PASS; no application launched')
