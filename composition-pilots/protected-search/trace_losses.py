"""Revisit all nine old regressions and test alternative causes, with no fitting."""
from shared import *
from itertools import combinations

def main():
    amendment()
    calls=vocabularies()['screened']
    w=policy()
    out={}
    for seed in Q.SEEDS:
        for j,record in enumerate(oldread(f'draw-{seed}.json')):
            a,b=[record['arms'][name]['outcomes']['designed'] for name in ('primitive','screened')]
            if not (a['verified'] and not b['verified']):continue
            t=Q.task(seed,j)
            demo=t.demos+(decode(a['query']),)
            goal=t.goals+(a['answer'].encode(),)
            def trial(ids,back=False,cap=1600,width=8):
                pack=E.pack([calls[k] for k in ids],Q.ORDER+997*j)
                if back:pack[False].sort(key=lambda v:v[2])
                r=E.search(E.initial(demo),E.bindings(demo),goal,pack,'blend',w,cap,width)
                return dict(program=r['program'],ok=E.trusted(t,r['program']),attempts=r['proposals'])
            rr={''.join(map(str,ids)):trial(ids) for m in range(4) for ids in combinations(range(3),m)}
            for k,ref in [('',a),('012',b)]:
                assert list(rr[k]['program'] or [])==(ref['program'] or []) and rr[k]['ok']==ref['verified']
            rr['back']=trial(range(3),True)
            rr['budget']=trial(range(3),cap=5000)
            rr['wide']=trial(range(3),cap=5000,width=24)
            out[t.tid]=dict(shape=t.shape,runs=rr)
    assert len(out)==9
    save('old-losses.json',out)
    print({k:sum(t['runs'][k]['ok'] for t in out.values()) for k in rr})
    for tid,t in out.items():print(tid,[k for k,v in t['runs'].items() if v['ok']])
if __name__=='__main__':main()
