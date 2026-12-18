from recount import *
from lengths import variants

def score_lengths():
    summary=[]; choices=[]; details=[]
    for n in [3,2,1]:
        split=f'{n}+{6-n}'
        meta={}
        for s,k in enumerate(SEEDS):
            seed=k+410000
            rows,target=variants(seed,n)
            rank=0
            seen=set()
            for i,(family,p,a,b,*_) in enumerate(rows):
                x=inputs(seed+OFFSET,i)
                test=inputs(seed+OFFSET,i,True)
                assert not set(map(tuple,x)).intersection(map(tuple,test))
                assert np.array_equal(answer(p,x),reference(p,x))
                assert np.array_equal(answer(p,test),reference(p,test))
                if family=='weave':
                    rank+=1
                    seen.add(tuple(sorted([a,b])))
                meta[s,i+1]=target,family,''.join(map(str,p)),rank if family=='weave' else 0
            assert len(seen)==rank==24
        for s,m,run in collapse(read(D/f'length-{n}-runs.csv'),split):
            arm=['plain','open','hint','free'][m]
            prev='-'; count=0; first=None
            for row in run:
                i=int(row['i'])
                true,kind,truth,rank=meta[s,i]
                assert row['result']==truth and row['before']==prev
                prev=row['after']
                count+=int(kind=='weave')
                if prev==true and first is None:first=count
                via=int(row['family']=='4')
                details.append(dict(split=split,seed=SEEDS[s]+410000,arm=arm,i=i,kind=kind,rank=rank,
                                    program=truth,layout=via,other_hit=int(int(row['family'])<3),
                                    before=row['before'],after=prev,target=true,steps=int(row['steps']),ns=int(row['ns'])))
            if m>=2:
                choices.append(dict(split=split,seed=SEEDS[s]+410000,arm=arm,target=true,
                    final=prev,first_exact=first,exact=int(true==prev),right_length=int(prev.count('A')==n),
                    right_pattern=int(prev[:7]==true[:7])))
        for arm in ('plain','open','hint','free'):
            group=[r for r in details if r['split']==split and r['arm']==arm]
            assert len(group)==2048
            f=[r for r in choices if r['arm']==arm and r['split']==split]
            for kind in ('all','weave','later','random'):
                subset=[r for r in group if kind=='all' or r['kind']==kind or (kind=='later' and r['rank']>4)]
                summary.append(dict(split=split,arm=arm,kind=kind,n=len(subset),
                 layout_hits=sum(r['layout'] for r in subset),other_hits=sum(r['other_hit'] for r in subset),
                 steps=sum(r['steps'] for r in subset),ms=sum(r['ns'] for r in subset)/1e6,
                 final_exact=sum(r['exact'] for r in f) if f else '',length_exact=sum(r['right_length'] for r in f) if f else ''))
    write(D/'length-summary.csv',summary)
    write(D/'length-choices.csv',choices)
    write(D/'length-scores.csv',details)
if __name__=='__main__':score_lengths()
