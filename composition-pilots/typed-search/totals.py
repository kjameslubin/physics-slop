from final_run import *

def score(rows,key):
    rr=[v['runs'][key] for v in rows]
    r=totals(rows,key)
    r['verified']=sum(x['strict_first'] if 'strict_first' in x else x['strict'] for x in rr)
    r['verified_10k']=sum(x['strict_charge']<=10000 for x in rr)
    r['verified_charge']=sum(x['strict_charge'] for x in rr)
    r['requests']=sum(x['costs']['requests'] for x in rr)
    if 'success' in rr[0]:
        r.update(question=sum(x['success'] for x in rr),
                 verified_question=sum(x['strict_success'] for x in rr),
                 any_valid=sum(bool(x['strict_valid']) for x in rr),
                 probe_inner=sum(x['probe_cost'].get('inner',0) for x in rr),
                 probe_ms=round(sum(x['probe_ms'] for x in rr),2))
    return r

def paired(rows,x,y):
    a=[r['runs'] for r in rows]
    ok=lambda r:r['strict'] if 'strict' in r else r['strict_first']
    both=[p for p in a if ok(p[x]) and ok(p[y])]
    gains=[r[x]['strict_charge']-r[y]['strict_charge'] for r in a]
    return dict(gain=sum(gains),cheaper=sum(v>0 for v in gains),dearer=sum(v<0 for v in gains),
                same=sum(v==0 for v in gains),wins=sum(not ok(p[x]) and ok(p[y]) for p in a),
                losses=sum(ok(p[x]) and not ok(p[y]) for p in a),both=len(both),
                identical=sum(r[x]['fits'][0]['raw']==r[y]['fits'][0]['raw'] for r in both))

def process():
    freeze()
    out={}
    shared=set(t['task'] for t in load('overlap.json')['matches'])
    for s in ('known','new','early'):
        rows=load('strict-'+s+'.json')
        groups={'all':rows,'config':[v for v in rows if v['kind'] in ('tree','notes')],
                'plain':[v for v in rows if v['kind'] in ('file','local')],
                'without_matches':[v for v in rows if v['name'] not in shared],
                'nonsource':[v for v in rows if v['name'] not in ('all','basename')]}
        for v in rows:groups.setdefault('task_'+v['name'],[]).append(v)
        out[s]={}
        for name,subset in groups.items():
            if not subset:continue
            result={k:score(subset,k) for k in rows[0]['runs']}
            result['guide_pairing']=paired(subset,'base','chosen')
            if s=='early':result['recent_pairing']=paired(subset,'recent_base','recent')
            out[s][name]=result
        print(s)
        for tag,value in out[s]['all'].items():print(tag,*value.values())
    val=load('selection.json')
    out['screen']=dict(sum_attempts=sum(totals(val['rows'],t)['attempts'] for t in val['rows'][0]['runs']),
                       inner=sum(totals(val['rows'],t)['inner'] for t in val['rows'][0]['runs']))
    save('totals.json',out)
if __name__=='__main__':process()
