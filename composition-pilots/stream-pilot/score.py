"""Evaluate locked choices on new examples. Report costs on all attempts."""
from engine import DIR,SEEDS,Engine,np,json
from world import stream,examples,answer,canon
import csv,sys

def write(file,data):
    with (DIR/file).open('w',newline='') as f:
        w=csv.DictWriter(f,fieldnames=list(data[0]))
        w.writeheader()
        w.writerows(data)

def fmt(p):
    if p is None:
        return 'miss'
    return ' '.join('ABC'[t//2]+str(t%2) if t<6 else 'S'+str(t//2-2)+('.swap' if t%2 else '') for t in p) or 'id'

def evaluate(seed,arm,shift=0):
    e=Engine(seed)
    tasks,small,pair=stream(seed+shift)
    records=json.loads((DIR/f'choices-{arm}-{seed}.json').read_text())
    assert len(records)==len(tasks)
    pred=[]
    totals=np.zeros(3)
    for i,((level,truth),r) in enumerate(zip(tasks,records)):
        x=examples(seed+shift,i,True)
        target=answer(truth,x)
        p=r['program']
        y=e.run(p,x).astype('int32') if p is not None else np.full(len(target),-1,dtype='int32')
        pred.append(y)
        n=int((y==target).sum())
        lib=[tuple(p) for p in r.get('library',[])]
        lifted=r.get('promoted')
        totals+=[r['seconds'],r['steps'],n>=.95*1024]
        yield dict(seed=seed,arm=arm,i=i+1,level=level,truth=fmt(truth),picked=fmt(p),
                   beam=fmt(r.get('beam_trace')),matched=int(p==list(truth)),
                   hit=int(r['beam_hit']),found=int(p is not None),success=int(n>=.95*1024),correct=n,n=len(y),
                   steps=r['steps'],beam_steps=r['beam_steps'],search_steps=r['search_steps'],checks=r['checks'],
                   candidates=r['candidates'],macs=r['macs'],seconds=r['seconds'],update_s=r['update_s'],
                   fallback_s=r['fallback_s'],beam_s=r['beam_s'],skills=len(lib),
                   triples=len(set(lib)&set(small)),pairs=len(set(lib)&set(pair)),
                   new=fmt(lifted['body']) if lifted else '',proposals=r.get('mining_proposals',0),
                   cumulative_s=totals[0],cumulative_steps=int(totals[1]),cumulative_pass=int(totals[2]))
    np.savez_compressed(DIR/f'pred-{arm}-{seed}.npz',y=np.stack(pred))

def summarize(arm,rows):
    for group in ('short','middle','deep','unrelated','deep_early','deep_late','all'):
        if group.startswith('deep_'):
            v=[r for r in rows if r['level']=='deep' and (r['i']<=80)==(group=='deep_early')]
        else:
            v=[r for r in rows if group in ('all',r['level'])]
        def total(k):
            return sum(r[k] for r in v)
        yield dict(arm=arm,level=group,tasks=len(v),success=total('success'),found=total('found'),
            hits=total('correct'),accuracy=total('correct')/total('n'),beam_hits=total('hit'),
            steps=total('steps'),avg_steps=total('steps')/len(v),seconds=total('seconds'),
            ms=1000*total('seconds')/len(v),update_s=total('update_s'),beam_s=total('beam_s'),
            fallback_s=total('fallback_s'),gmac=total('macs')/1e9,proposals=total('proposals'))

def report(arms,out,shift=0):
    rows=[]
    summary=[]
    for arm in arms:
        part=[r for s in SEEDS for r in evaluate(s,arm,shift)]
        rows.extend(part)
        summary.extend(summarize(arm,part))
    write(out+'scores.csv',rows)
    write(out+'summary.csv',summary)
    for v in summary:
        print('{arm:8} {level:10} {tasks:3} {success:3} {accuracy:7.3%} {beam_hits:4} {avg_steps:9.0f} {seconds:6.3f} {ms:6.2f} {gmac:6.3f}'.format(**v))
    for r in rows:
        if r['i']==56 and r['arm']!='meet':
            print(r['arm'],r['seed'],r['triples'],r['pairs'])

if __name__=='__main__':
    report(['meet','fixed','random','guided'],'')
