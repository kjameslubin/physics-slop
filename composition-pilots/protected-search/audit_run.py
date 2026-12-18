"""Reproduce all search decisions with no further Unix launches and summarize."""
from compare import *
from teacher import past,mine,generate,train
import statistics

def clean(x):
    if isinstance(x,(tuple,list)):return [clean(v) for v in x]
    if isinstance(x,dict):return {k:clean(v) for k,v in x.items() if not k.endswith('ms')}
    return x
def differ(xs,ys):
    d=list(range(len(ys)+1))
    for j,x in enumerate(xs):
        last=d
        d=[j+1]
        for i,y in enumerate(ys):d.append(min(last[i+1]+1,d[-1]+1,last[i]+(x!=y)))
    return d[-1]
def summarize(rows):
    names=list(rows[0]['results'])
    stats={}
    for name in names:
        group=[x['results'][name] for x in rows]
        stats[name]=dict(solved=sum(t['ok'] for t in group),
               wrong=sum(bool(t['program'] and not t['ok']) for t in group),
               none=sum(t['program'] is None for t in group),
               uses=sum(t['ok'] and t['calls']>0 for t in group),
               proposed=sum(x['stages'].get(name,{}).get('macro_proposals',0) for x in rows),
               attempts=sum(name in x['stages'] for x in rows),
               work=sum(t['work'] for t in group),ms=sum(t['ms'] for t in group),
               median=statistics.median(t['ms'] for t in group),
               by_cap={str(v):sum(t['ok'] and t['work']<=v for t in group) for v in (12000,24000,36000,48000)})
    changes={}
    for name in ('mixed','actions','frequency','wide_mixed','wide_actions','wide_frequency'):
        other='wide_primitive' if name.startswith('wide_') else 'primitive'
        diff=[]
        for r in rows:
            a,b=r['results'][other],r['results'][name]
            if a['ok']==b['ok']:continue
            show=lambda x:visible(r['stages'][x['stage']]['solutions'][0]['trace']) if x['program'] else None
            diff.append(dict(domain=r['domain'],id=r['j'],shape=r['shape'],change=int(b['ok'])-int(a['ok']),
                             prim=show(a),other=show(b)))
        changes[name]=diff
    all_a=[r['rivals'] for r in rows]
    wrong=[a for a in all_a if 'beam' in a and not a['ok']]
    rivals=dict(first_ok=sum(r['ok'] for r in all_a),wrong=len(wrong),no_fit=sum('beam' not in r for r in all_a))
    for name in ('edits','beam'):
        d=[r[name] for r in wrong]
        rivals[name]=dict(covered=sum(bool(t['valid']) for t in d),solved=sum(t['solved'] for t in d),
             costs=sum(t['work'] for t in d),ms=sum(t['ms'] for t in d),paths=sum(len(t['paths']) for t in d),
             all_solved=sum(r.get(name,{}).get('solved',False) for r in all_a),
             above=sum(t['work']>CAP for t in d),
             multi_change=sum(any(differ(groups(t['paths'][0]),groups(t['paths'][i]))>=2 for i in t['valid']) for t in d))
    rivals['joint']=sum(bool(a['edits']['valid'] or a['beam']['valid']) for a in wrong)
    return dict(stats=stats,changes=changes,rivals=rivals)

def main():
    check()
    all_runs=load('runs.json')
    rows=[x for z in all_runs for x in z['items']]
    assert len(rows)==len(set((r['domain'],r['j']) for r in rows))==128
    summary={name:summarize([x for x in rows if x['domain']==name]) for name in DOMAINS}
    summary['both']=summarize(rows)
    report=dict(summaries=summary,checks=sum(z['labels'] for z in all_runs),unix_ms=sum(z['unix_ms'] for z in all_runs),
                phases=sum(len(r['stages']) for r in rows),hash=E.digest(HOME/'runs.json'))
    save('scores.json',report)
    for d,s in summary.items():
        print(d,[(k,v['solved']) for k,v in s['stats'].items()],s['rivals'],flush=True)
    p=past()
    calls,library=mine(p)
    f=load('training.json')
    assert clean(calls)==f['calls'] and clean(library)==f['library'] and clean(p)==f['sources']
    x,a,b=generate(p,calls)
    v=train(x,a,b,len(calls))
    assert all(np.array_equal(y,z) for y,z in zip(v,parameters(),strict=True))
    m=Machine();_=m.freq
    question=Q.review_case()
    for j,record in enumerate(all_runs):
        new=evaluate(m,j,question,verify=False)
        assert clean(new)==clean(record),j
    check()
    save('replay.json',dict(weights='exact',tasks=len(rows),matched_stages=report['phases'],
                            fingerprint=report['hash'],omitted='elapsed time and rerunning external Unix labels'))
    print('Replay passed',report['phases'])
if __name__=='__main__':main()
