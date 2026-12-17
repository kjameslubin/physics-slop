from evaluate import *
from layouts import layout_cases,OFFSET

def score_layout():
    rows=[]
    learning=[]
    for seed,arm,records in selected('layout-runs.csv'):
        tasks,mask,left,right=layout_cases(seed)
        true=mask+str(left)+str(right)
        rank=0
        pairs=set()
        for i,(r,(kind,p,j,k,arg,rate)) in enumerate(zip(records,tasks)):
            if kind=='weave':
                rank+=1
                pair=tuple(sorted((j,k)))
                assert pair not in pairs
                pairs.add(pair)
            fit=tuple(map(int,r['result']))
            tr=inputs(seed+OFFSET,i)
            assert np.array_equal(answer(fit,tr),answer(p,tr))
            x=inputs(seed+OFFSET,i,True)
            hits=int(np.all(answer(fit,x)==answer(p,x),axis=1).sum())
            rows.append(dict(**r,kind=kind,rate=rate,truth=pack(p),same=int(p==fit),
                            rank=rank if kind=='weave' else 0,first=int(kind=='weave' and rank==1),
                            target_mask=true,bound=int(r['before']==true),pair=f'{j}/{k}' if kind=='weave' else '',
                            correct=hits,passed=int(hits>=.95*TEST),library=int(r['family']!='3')))
            if arm=='layout' and r['before']!=r['after']:
                learning.append(dict(seed=seed,i=i+1,examples=rank,guess=r['after'],true=true))
        assert rank==24
        if arm=='layout':
            print(seed,true,r['after'],r['probes'],r['changes'])
    write('layout-learning.csv',learning)
    write('layout-scores.csv',rows)
    summary(rows,'layout-')
if __name__=='__main__':
    score_layout()
