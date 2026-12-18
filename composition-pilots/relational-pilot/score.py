from fit_queries import *
from sql_query import connect,emit
import csv

def read(file):
    return json.loads((ROOT/file).read_text())
def write(file,rows):
    with (ROOT/file).open('w',newline='') as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)

def evaluate(items,offset=0,prefix=''):
    records=[]
    modes=sorted(set(r['mode'] for r in items))
    for task in sorted(set(r['task'] for r in items)):
        worlds=[make(task+offset,i,2) for i in range(16)]
        x=table(worlds)
        for r in [r for r in items if r['task']==task]:
            y=np.stack([truth(w,r['policy']=='parity') for w in worlds])
            pred=predict(x,r['chosen'],r['code']).reshape(y.shape) if r['chosen'] else ~y
            records.append(dict(**r,whole=int(np.sum((y==pred).all(1))),n=16,parcel=int((y==pred).sum()),total=int(y.size)))
    write(prefix+'scores.csv',records)
    agg=[]
    for policy in ('recall','parity'):
        for mode in modes:
            rows=[r for r in records if r['mode']==mode and r['policy']==policy]
            if not rows:continue
            def total(k):return sum(r[k] for r in rows)
            agg.append(dict(policy=policy,mode=mode,tasks=len(rows),all16=sum(r['whole']==16 for r in rows),
                whole=total('whole'),n=total('n'),parcel=total('parcel'),total=total('total'),
                median=float(np.median([r['checked'] for r in rows])),triples=total('checked'),
                elapsed=total('elapsed'),construction=total('construction')))
            print(*agg[-1].values(),flush=True)
    write(prefix+'summary.csv',agg)

def sample(r):
    q=emit(r)
    (ROOT/'recall.sql').write_text(q)
    tests=0
    for i in range(16):
        w=make(0,i,2)
        db=connect(w)
        got=[a[0] for a in db.execute(q)]
        assert got==list(np.flatnonzero(truth(w)))
        db.close()
        tests+=1
    for i in range(16):
        w=make(0,i,2)
        db=connect(w)
        t=truth(w)
        for crate in range(w.n,w.n+w.width):
            ids=np.flatnonzero(w.last[0,:w.n]==crate)
            if len(ids)<3 or t[ids].any():continue
            for target in range(w.n+w.width,w.n+2*w.width):
                change=w._replace(last=w.last.copy())
                change.last[0,crate]=target
                after=truth(change)
                if int((t!=after).sum())<2:continue
                db.execute('INSERT INTO history VALUES(0,?,?,2)',(crate,target))
                assert list(np.flatnonzero(after))==[a[0] for a in db.execute(q)]
                sql='\n'.join(db.iterdump())
                (ROOT/'sample.sql').write_text(sql+'\n')
                (ROOT/'change.json').write_text(json.dumps(dict(case=i,depth=w.depth,crate=crate,
                   contents=ids.tolist(),old=int(w.last[0,crate]),new=target,
                   newly_flagged=np.flatnonzero((~t)&after).tolist(),cleared=np.flatnonzero(w.leaf[2]&np.isin(np.arange(w.n),ids)).tolist(),
                   before=np.flatnonzero(t).tolist(),after=np.flatnonzero(after).tolist(),sql_tests=tests),indent=2)+'\n')
                print('moved',i,w.depth,crate,ids,target,np.flatnonzero(t!=after))
                db.close()
                return
        db.close()
    raise RuntimeError('no intervention found')
if __name__=='__main__':
    items=read('choices.json')['items']
    evaluate(items)
    sample(next(r for r in items if r['mode']=='neural' and r['policy']=='recall' and r['task']==0))
