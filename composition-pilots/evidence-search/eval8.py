from evidence import *
TEST=('lower_first_hit','upper_last_file','fold_hits','reverse_all','sort_all','unique_hits','hit_count','subdirs')
SEEDS=(931408,384801,558087,146419)
ARMS=('four','six','position','hand','all','vary','learn','bag')
def reference(row,i,key):
    p,f,h=contents(row,i)
    if key=='lower_first_hit':return 'S',h[0].lower()
    if key=='upper_last_file':return 'S',f[-1].upper()
    if key=='fold_hits':return 'SS',tuple(v.lower() for v in h)
    if key=='reverse_all':return 'SS',tuple(reversed(f))
    if key=='sort_all':return 'SS',tuple(sorted(f))
    if key=='unique_hits':return 'SS',tuple(dict.fromkeys(h))
    if key=='hit_count':return 'I',len(h)
    if key=='subdirs':return 'I',sum(x.is_dir() for x in p.iterdir())
    raise ValueError(key)

def bag(obs,y):
    # A further untrained control. Compare whole multisets or either endpoint.
    out=[]
    for root in obs:
        best=0
        for q in root:
            evidence=[0]*3
            for (_,v,_),(kind,goal) in zip(q,y):
                names=[p[-1].lower() for p in v]
                if kind=='I':evidence[0]+=len(v)==goal
                elif kind=='SS':
                    tgt=[s.lower() for s in goal]
                    evidence[0]+=Counter(names)==Counter(tgt)
                    evidence[1]+=list(dict.fromkeys(names))==tgt
                else:
                    evidence[1]+=names[:1]==[goal.lower()]
                    evidence[2]+=names[-1:]==[goal.lower()]
            best=max(best,max(evidence))
        out.append(best/len(y))
    return out,len(obs)*len(PROBES)
def one(job):
    phase,seed,flip=job
    model=read('model.json')['rules']
    rng=random.Random(seed*101)
    with tempfile.TemporaryDirectory() as tmp:
        rows,ds=fixtures(Path(tmp),seed,flip,phase)
        records=[]
        for name,idx in zip(TEST,targets(seed)):
            y=[reference(row,idx,name) for row in rows]
            if phase=='shared':
                for row in rows[:6]:assert len({frozenset(contents(row,k)[1]) for k in range(K)})==1
            answers={k:tuple(reference(row,k,name) for row in rows[:6]) for k in range(K)}
            arms=list(ARMS);rng.shuffle(arms)
            runs={}
            for tag in arms:
                fn=bag if tag=='bag' else lambda obs,v:rank(obs,v,tag,model)
                r=race(ds,y[:6],flip,fn)
                runs[tag]=grade(r,ds,y)
            records.append(dict(phase=phase,seed=seed,flip=flip,name=name,idx=idx,goals=y[:6],
                                ambiguous=sum(a==tuple(y[:6]) for a in answers.values())>1,runs=runs))
        return records
def summary(records):
    out={}
    for tag in ARMS:
        rr=[v['runs'][tag] for v in records]
        out[tag]=dict(n=len(rr),first=sum(v['runs'][tag]['order'][0]==v['idx'] for v in records),
          ties=sum(r['scores'].count(max(r['scores']))>1 for r in rr),
          correct=sum(r['ok'] for r in rr),by3k=sum(r['charge']<=3000 for r in rr),by10k=sum(r['charge']<=10000 for r in rr),
          charge=sum(r['charge'] for r in rr),attempts=sum(r['attempts'] for r in rr),
          inner=sum(r['costs']['inner'] for r in rr),obs=sum(r['costs']['requests'] for r in rr),
          evidence_work=sum(r['features'] for r in rr),score_ms=round(sum(r['score_ms'] for r in rr),2),
          total_ms=round(sum(r['ms'] for r in rr),2))
    return out
def lock():
    f.seal()
    files=['roots.py','eval8.py','imports.py','evidence.py','fit.py','train.json','model.json','protocol.md',
           '../search-allocation/replication-lock.json','../search-allocation-review/position.py','../search-allocation-review/compare.py']
    hashes={k:digest(k) for k in files}
    if not (OUT/'lock.json').exists():save('lock.json',hashes)
    assert hashes==read('lock.json')
if __name__=='__main__':
    lock()
    with ProcessPoolExecutor(max_workers=4) as pool:
        for phase in ('shared','partial'):
            t=perf_counter()
            records=sum(pool.map(one,[(phase,s+(0 if phase=='shared' else 5000000),bool(i%2)) for i,s in enumerate(SEEDS)]),[])
            totals=summary(records)
            save(phase+'.json',dict(wall_s=perf_counter()-t,rows=records,totals=totals))
            print(phase,[(k,v['first'],v['correct'],v['charge']) for k,v in totals.items()],flush=True)
    lock()
