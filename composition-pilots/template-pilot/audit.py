"""Cross-check binary inputs, search results, promotions, and the order intervention."""
from evaluate import *
from layouts import layout_cases,masks,OFFSET
from scramble import scramble
from collections import Counter

def reference(p,rows):
    a,b,d,u,v=rows.astype('int64').T
    for t in p:
        param=u if t%2==0 else v
        if t<2:
            value=(a+(a<0)*(a%2))//2+b+param
        elif t<4:
            value=(a+abs(a))//2+param-d
        else:
            value=np.where(a>500000,500000,np.where(a< -500000,-500000,a))
            value=value+(2*(b>0).astype(int)-1)*d-param
        a,b,d=b,d,value
    return np.column_stack((a,b,d))

def canonical(p):
    return min(p,flip(p,1))

def blocks(programs):
    seen=set(map(canonical,programs))
    counts=Counter()
    for w in seen:
        counts.update({canonical(w[0:6]),canonical(w[1:7])})
    return {p for p,n in counts.items() if n>=3}

def layout_supported(learned,key,p):
    a=int(key[-2]);b=int(key[-1])
    u=tuple(t for m,t in zip(key[:7],p) if m=='A')
    v=tuple(t for m,t in zip(key[:7],p) if m=='B')
    if canonical(u) in {canonical(w[a:a+3]) for w in learned} and canonical(v) in {canonical(w[b:b+3]) for w in learned}:
        return u,v
    return None

def check(prefix,stats):
    rows=load(prefix+'scores.csv')
    by=defaultdict(dict)
    for r in rows:
        by[int(r['seed']),r['arm']][int(r['i'])-1]=r
    arms={a for s,a in by}
    shift=0 if not prefix else OFFSET
    source=ROOT/({'':'training.bin','layout-':'layout.bin','scramble-':'scramble.bin'}[prefix])
    binary=np.fromfile(source,dtype='<i4').reshape(len(SEEDS),256,64,8)
    for idx,seed in enumerate(SEEDS):
        cases=generate(seed) if not prefix else layout_cases(seed)[0] if prefix=='layout-' else scramble(seed)
        assert len(set(r[1] for r in cases))==N
        paths=[tuple(map(int,by[seed,'plain'][i]['result'])) for i in range(N)]
        learned=blocks(paths[:64])
        if prefix:
            pool=[]
            last='-'
        for i,row in enumerate(cases):
            p=row[1]
            train=binary[idx,i,:,:5]
            test=inputs(seed+shift,i,True)
            assert np.array_equal(train,inputs(seed+shift,i))
            assert len(np.unique(np.vstack([train,test]),axis=0))==64+TEST
            assert np.array_equal(reference(p,train),binary[idx,i,:,5:])
            assert np.array_equal(reference(p,test),answer(p,test))
            assert p==paths[i]
            stats['training_examples']+=64
            stats['test_examples']+=TEST
            for a in arms:
                r=by[seed,a][i]
                assert r['result']==pack(p) and int(r['correct'])==TEST and int(r['passed'])==1
                if a=='plain' or i<64:
                    # Number of leaves visited by the lexicographic prefix tree.
                    assert int(r['screen'])==1+int(pack(p),6)
                stats['selected_programs']+=1
            if prefix:
                r=by[seed,'layout'][i]
                assert last==r['before']
                if int(r['family'])==4:
                    assert layout_supported(learned,last,p)
                    stats['layout_calls']+=1
                if i>=64 and int(r['family'])>=3:
                    pool.append(p)
                if last!=r['after']:
                    last=r['after']
                    evidence=set(layout_supported(learned,last,q) for q in pool)-{None}
                    assert len(evidence)>=4
                    stats['layout_promotions']+=1
            elif row[0]=='hole':
                _,_,j,pos,arg,_=row
                demos=[z for z in cases[:64] if z[2]==j]
                assert len(demos)==3 and len({z[4] for z in demos})==3
                assert all(z[4]!=arg and z[3]==pos for z in demos)
                stats['fresh_fillers']+=1
            elif row[0]=='insert':
                _,_,j,pos,arg,_=row
                known=canonical(p[:pos]+p[pos+1:]) in learned
                assert known and all(z[3] in (0,6) for z in cases[:64] if z[2]==j)
                stats['interior_insertions']+=1
        if prefix=='layout-':
            a=layout_cases(seed)
            key=a[1]+str(a[2])+str(a[3])
            assert last==key
            pair=set()
            for kind,p,j,k,_,_ in cases:
                if kind=='weave':
                    pair.add(tuple(sorted((j,k))))
            assert len(pair)==24
        if prefix=='scramble-':
            old=layout_cases(seed)
            masks_seen=set()
            for (kind,p,mask),(_,q,*_) in zip(cases,old[0]):
                if kind=='weave':
                    assert mask not in masks_seen and q!=p
                    masks_seen.add(mask)
                    for t in 'ABX':
                        assert [a for a,m in zip(p,mask) if m==t]==[a for a,m in zip(q,old[1]) if m==t]
                    stats['order_controls']+=1
                else:
                    assert p==q
    for row in load(prefix+'summary.csv'):
        if row['group']!='all':
            continue
        arm=row['arm']
        subset=[r for r in rows if r['arm']==arm]
        assert int(row['steps'])==sum(int(r['steps']) for r in subset)
        assert abs(float(row['milliseconds'])-sum(int(r['ns']) for r in subset)/1e6)<1e-5

if __name__=='__main__':
    counts=Counter()
    for prefix in ('','layout-','scramble-'):
        check(prefix,counts)
        print(prefix or 'primary','verified',flush=True)
    print(counts)
    (ROOT/'audit.json').write_text(json.dumps(dict(counts),indent=2)+'\n')
