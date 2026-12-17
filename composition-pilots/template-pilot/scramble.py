from layouts import *
from evaluate import pack,summary,write,selected
import sys

def scramble(seed):
    tasks,mask,a,b=layout_cases(seed)
    g=np.random.default_rng([736924,seed])
    opts=[x for x in masks() if x!=mask]
    g.shuffle(opts)
    seen={r[1] for r in tasks}
    results=[]
    for kind,p,j,k,t,r in tasks:
        if kind=='weave':
            for i in range(len(opts)-1,-1,-1):
                m=opts[i]
                values={c:iter([u for u,v in zip(p,mask) if v==c]) for c in 'ABX'}
                q=tuple(next(values[c]) for c in m)
                if q not in seen:
                    break
            assert q not in seen and sorted(p)==sorted(q)
            opts.pop(i)
            p=q
            seen.add(q)
        else:
            m='-'
        results.append((kind,p,m))
    return results

if __name__=='__main__':
    if sys.argv[1]=='prepare':
        with (ROOT/'scramble.bin').open('wb') as f:
            for s in SEEDS:
                for i,(_,p,_) in enumerate(scramble(s)):
                    x=inputs(s+OFFSET,i)
                    np.c_[x,answer(p,x)].astype('<i4').tofile(f)
    else:
        rows=[]
        for s,arm,items in selected('scramble-runs.csv'):
            rank=0
            for i,(r,(kind,p,m)) in enumerate(zip(items,scramble(s))):
                rank+=int(kind=='weave')
                got=tuple(map(int,r['result']))
                x=inputs(s+OFFSET,i,True)
                hits=int(np.sum(np.all(answer(got,x)==answer(p,x),axis=1)))
                rows.append(dict(**r,truth=pack(p),kind=kind,mask=m,rank=rank if kind=='weave' else 0,
                            same=int(got==p),passed=int(hits>=TEST*.95),correct=hits,
                            library=int(r['family']!='3'),first=int(kind=='weave' and rank==1),rate=-1))
        write('scramble-scores.csv',rows)
        summary(rows,'scramble-')
