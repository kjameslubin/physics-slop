from run import *
from scramble import scramble
from collections import defaultdict,Counter
import csv,json
def read(path):
    with path.open() as f:return list(csv.DictReader(f))
def write(path,rows):
    with path.open('w') as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)
def reference(p,X):
    a,b,c,u,v=X.astype('int64').T
    for t in p:
        k=u if t%2==0 else v
        if t<2:
            out=(a+((a<0)&(a%2==1)))//2+b+k
        elif t<4:
            out=(a+abs(a))//2-c+k
        else:
            limited=np.where(abs(a)>500000,500000*np.sign(a),a)
            out=limited+(2*(b>0)-1)*c-k
        a,b,c=b,c,out
    return np.stack([a,b,c],axis=1)
def describe(g,s):
    seed=SEEDS[s]+(240000 if g=='fresh' else 0)
    if g=='scramble':
        tasks=scramble(seed)
        target=None
    elif g=='primary':
        from cases import generate
        tasks=generate(seed)
        target=None
    else:
        tasks,mask,left,right=layout_cases(seed)
        target=mask+str(left)+str(right)
    return seed,tasks,target
def collapse(rows,group):
    by=defaultdict(lambda:defaultdict(list))
    for r in rows:
        by[int(r['stream']),int(r['mode'])][int(r['rep'])].append(r)
    for (s,m),runs in sorted(by.items()):
        assert len(runs)==5
        for trial in runs.values():
            assert len(trial)==256
            for one,two in zip(trial,runs[0]):
                assert all(one[k]==two[k] for k in one if k not in ('rep','ns','build_ns'))
        median=sorted(runs,key=lambda i:sum(int(x['ns']) for x in runs[i]))[2]
        yield s,m,runs[median]
def score(g):
    src={};scored=[];learning=[]
    if g!='fresh':
        for r in read(BASE/('scores.csv' if g=='primary' else g+'-scores.csv')):
            src[int(r['seed']),r['arm'],int(r['i'])]=r
    binary=np.fromfile((D if g=='fresh' else BASE)/('training.bin' if g=='primary' else g+'.bin'),dtype='<i4').reshape(8,256,64,8)
    inputs_checked=0
    tests=0
    table={}
    for s in range(8):
        seed,tasks,target=describe(g,s)
        idx=0
        pairs=set()
        for i,(kind,p,*extra) in enumerate(tasks):
            if kind=='weave':
                idx+=1
                if target:
                    pair=tuple(sorted(extra[:2]))
                    assert pair not in pairs
                    pairs.add(pair)
            actual_seed=seed if g=='primary' else seed+OFFSET
            train=inputs(actual_seed,i)
            test=inputs(actual_seed,i,True)
            assert np.array_equal(train,binary[s,i,:,:5])
            assert np.array_equal(reference(p,train),binary[s,i,:,5:])
            assert np.array_equal(reference(p,test),answer(p,test))
            assert len(set(map(tuple,train)).intersection(map(tuple,test)))==0
            inputs_checked+=len(train)
            tests+=len(test)
            truth=''.join(map(str,p))
            table[s,i+1]=kind,truth,idx if kind=='weave' else 0
        if target:assert len(pairs)==24
    for (seed,arm,i),r in src.items():
        kind,truth,rank=table[SEEDS.index(seed),i]
        assert r['kind']==kind and r['result']==truth==r['truth'] and int(r['correct'])==1024
        if arm=='plain':
            # Count the prefixes visited in the source depth-first lexicographic enumeration.
            t=int(truth,6)
            assert int(r['screen'])==t+1
            assert int(r['steps'])>=sum(1+int(truth[:k],6) for k in range(1,8))
    accounting=dict(group=g,source_entries=len(src),training_rows=inputs_checked,heldout_rows=tests)
    if g=='primary':return accounting,[],[]
    for s,m,trial in collapse(read(D/(g+'-runs.csv')),g):
        seed,tasks,target=describe(g,s)
        arm=['plain','open','layout'][m]
        count=0
        for r in trial:
            i=int(r['i'])
            kind,truth,rank=table[s,i]
            assert truth==r['result']
            if g!='fresh':
                b=src[seed,arm,i]
                assert all(r[k]==b[k] for k in ('family','before','after','result'))
            if kind=='weave':count+=1
            if m==2 and r['before']!=r['after']:
                learning.append(dict(group=g,seed=seed,i=i,weaves=count,guess=r['after'],target=target))
            scored.append(dict(group=g,seed=seed,arm=arm,i=i,kind=kind,rank=rank,program=truth,
                  steps=int(r['steps']),ns=int(r['ns']),build=int(r['build_ns']),via=int(r['family']!='3'),
                  layout_hit=int(r['family']=='4'),after=r['after'],before=r['before'],correct=1024))
    return accounting,scored,learning
def summarize(rows):
    for g in ['layout','scramble','fresh']:
        for arm in ['plain','open','layout']:
            data=[r for r in rows if r['arm']==arm and r['group']==g]
            assert len(data)==2048
            for k in ['all','support','mixed','intact','insert','hole','weave','early','later','random']:
                sub=[r for r in data if k=='all' or k==r['kind'] or (k=='early' and 0<r['rank']<=4)
                  or (k=='later' and r['rank']>4) or (k=='mixed' and r['i']>64)]
                total=lambda field:sum(r[field] for r in sub)
                yield dict(group=g,arm=arm,kind=k,n=len(sub),steps=total('steps'),ms=total('ns')/1e6,
                  build_ms=total('build')/1e6,via=total('via'),layout_hit=total('layout_hit'),correct=total('correct'))
if __name__=='__main__':
    checks=[];rows=[];learning=[]
    for g in ['primary','layout','scramble','fresh']:
        audit,selected,changes=score(g)
        checks.append(audit);rows.extend(selected);learning.extend(changes)
        print(audit,flush=True)
    write(D/'audit.csv',checks)
    write(D/'scores.csv',rows)
    write(D/'learning.csv',learning)
    write(D/'summary.csv',list(summarize(rows)))
