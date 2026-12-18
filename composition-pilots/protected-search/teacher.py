"""Mine short calls and train a next-action distribution on prior solutions."""
from shared import *
from itertools import permutations
from mine import normalize,bind
from collections import defaultdict

def past():
    # Recheck programs from the earlier search experiment. No later test programs.
    a=E.load('history.json')['records']
    runs={'history':[[r['tries'][-1] for r in a]],
          'calibrate':list(E.load('calibration.json')['runs'].values()),
          'promote':[E.load('pair-0.json')['current']],
          'final':[E.load('test-1009.json')['blend_base'],E.load('test-2017.json')['blend_base']]}
    ret={}
    for split,saved in runs.items():
        for j,t in enumerate(suite(split)):
            for batch in saved:
                row=batch[j]
                if not row['valid']:continue
                p=tuple(row['program'])
                assert E.run(t.demos,p)==t.goals and E.trusted(t,p)
                if all(predict(c,p)==oracle(*c,t.code) for c in stress_cases()):
                    ret[t.tid]=groups(p)
                    break
    return ret

def mine(paths):
    seen=defaultdict(set)
    for name,g in paths.items():
        for n in (2,3):
            for i in range(len(g)-n+1):
                if g[i] in E.INT:continue
                body,slot=normalize(expand(g[i:i+n]))
                if len(slot)<=1:seen[body].add(name)
    rng=random.Random(7361)
    tests=tuple(input_record(rng,n) for n in (3,6,8,12,14,17,19,25))+tuple(stress_cases())+tuple(Q.extra(44882))
    def signature(program):
        return tuple(E.atom(x,a,program) for x,a in tests)
    signatures={signature(p):p for p in E.ROW}
    signatures[signature(())]=()
    kept=[];pruned=[]
    for body in sorted(seen,key=lambda b:(len(groups(bind(b,('arg0',)))),len(b),-len(seen[b]),b)):
        p=bind(body,('arg0',))
        # Consider all proper subexpressions before using a longer spelling.
        g=groups(p)
        sig=signature(p)
        for i in range(len(g)):
            sub=expand(g[:i]+g[i+1:])
            if all(expr in E.ROW for expr in groups(sub)) and not any(x in ('length','countLF','size','shortest','widest') for x in sub[:-1]):
                if sig==signature(sub):signatures.setdefault(sig,sub)
        if sig in signatures:
            pruned.append(dict(body=body,shorter=signatures[sig]))
            continue
        signatures[sig]=p
        if len(seen[body])>=3:
            kept.append((body,len(seen[body])))
    kept.sort(key=lambda t:(-t[1],len(t[0]),t[0]))
    calls=[]
    for body,count in kept[:12]:
        for arg in (('arg0','arg1','arg2') if '$0' in body else ('arg0',)):
            calls.append(bind(body,(arg,)))
    return calls,dict(templates=kept[:12],pruned=pruned,cases=len(tests))

def features(state,args,target):
    # Aggregate only current rows, argument values and requested output.
    base=E.measure(state,target)
    stats=[]
    for rows,argv,(want,n,bag,num) in zip(state,args,target):
        distinct=set(rows)
        n1=max(1,len(rows)); n2=max(1,len(want))
        first=set();last=set();words=set()
        for row in rows:
            w=row.split()
            if w:
                first.add(w[0]+b'\n');last.add(w[-1]+b'\n');words.update(w)
        full=tuple(sorted(want))
        flags=[want==full,want==full[::-1],len(bag)==len(want),rows==tuple(sorted(rows)),
               len(distinct)==len(rows),len(want)==1,len(rows)==1,rows==want[::-1],
               n==len(first),n==len(last),n==len(words),len(first&bag)/n2,len(last&bag)/n2,
               sum(v.strip() in words for v in bag)/n2,sum(v.lower() in bag for v in distinct)/n1,
               sum(v.upper() in bag for v in distinct)/n1,
               all(v.lower()==v for v in want),all(v.upper()==v for v in want),
               sum(b' ' in v for v in rows)/n1,sum(b' ' in v for v in want)/n2]
        for arg in argv:
            cnt=sum(arg in v for v in rows)
            matches=sum(arg in v for v in want)
            flags.extend([cnt/n1,matches/n2,matches==0,matches==len(want),cnt==n,len(rows)-cnt==n,
                          abs(cnt-n)/max(1,cnt,abs(n)),arg.lower()==arg])
        stats.append(flags)
    return base+np.mean(np.asarray(stats,dtype='f'),axis=0).tolist()

def generate(paths,calls):
    rng=random.Random(45761)
    # Random two-step problems add coverage of simple actions. Longer target
    # programs come only from verified prior solutions.
    old=list(set(paths.values()))
    old.sort()
    extra=[(s,) for s in E.ROW]
    for _ in range(240):
        u,v=rng.choices(E.ROW,k=2)
        if u[0] not in ('size','countLF','length','shortest','widest'):extra.append((u,v))
    extended=[groups(c) for c in calls]
    X=[];A=[];B=[]
    for i in range(3600):
        g=rng.choice(old if i%5 else extra)
        perm=rng.sample(['arg0','arg1','arg2'],3)
        g=tuple(tuple(perm[int(k[3])] if k.startswith('arg') else k for k in expr) for expr in g)
        inp=tuple(input_record(rng,n) for n in (9,12,14,17,19,23))
        if i%2==0:inp+=(tuple(Q.extra(7020+i))[-1],)
        args=E.bindings(inp)
        x=E.initial(inp)
        y=E.run(inp,expand(g))
        target=E.prepare(y)
        for j,expr in enumerate(g):
            if expr in E.INT or E.output(x)==y:break
            z=tuple(E.atom(v,a,expr) for v,a in zip(x,args))
            if z!=x:
                X.append(features(x,args,target))
                A.append(E.ROW.index(expr))
                matching=[k for k,body in enumerate(extended) if body==g[j:j+len(body)]]
                B.append(1+max(matching,key=lambda k:len(extended[k])) if matching else 0)
            x=z
    return np.array(X,'f'),np.array(A),np.array(B)

def soft(x):
    y=np.exp(x-x.max(axis=-1,keepdims=True))
    return y/y.sum(axis=-1,keepdims=True)

def train(x,a,b,n):
    rng=np.random.default_rng(527)
    mean=x.mean(0);sd=np.maximum(x.std(0),.12)
    u=(x-mean)/sd
    size=len(E.ROW)
    labels=np.concatenate((np.eye(size,dtype='f')[a],np.eye(n+1,dtype='f')[b]),axis=1)
    w=rng.normal(0,.12,(x.shape[1],64)).astype('f');bias=np.zeros(64,'f')
    out=rng.normal(0,.12,(64,labels.shape[1])).astype('f');offset=np.zeros(labels.shape[1],'f')
    params=[w,bias,out,offset]
    mom=[np.zeros_like(p) for p in params];var=[v.copy() for v in mom]
    for i in range(1,1601):
        ids=rng.integers(len(x),size=128)
        h=np.tanh(u[ids]@w+bias)
        logit=h@out+offset
        probs=np.concatenate((soft(logit[:,:size]),soft(logit[:,size:])),axis=1)
        delta=(probs-labels[ids])/len(ids)
        d=(delta@out.T)*(1-h*h)
        for p,m,v,grad in zip(params,mom,var,[u[ids].T@d,d.sum(0),h.T@delta,delta.sum(0)]):
            m*=.9;m+=.1*grad;v*=.999;v+=.001*grad*grad
            p-=.004*np.sqrt(1-.999**i)/(1-.9**i)*m/(np.sqrt(v)+1e-8)
    return [mean,sd,*params]

def parameters():
    with np.load(HOME/'action.npz',allow_pickle=False) as f:return [f['arr_'+str(i)] for i in range(6)]
def predict_actions(x,params):
    m,sd,w,b,v,c=params
    logits=np.tanh(((np.asarray(x,'f')-m)/sd)@w+b)@v+c
    n=len(E.ROW)
    return soft(logits[:,:n]),soft(logits[:,n:])

if __name__=='__main__':
    assert not (HOME/'freeze.json').exists()
    amendment()
    start=ms();p=past();t1=ms();calls,library=mine(p);t2=ms()
    print(len(p),'past',len(calls),'bound calls',library['templates'],flush=True)
    x,a,b=generate(p,calls);t3=ms();model=train(x,a,b,len(calls));t4=ms()
    np.savez(HOME/'action.npz',*model)
    summary=dict(past_ms=t1-start,mining_ms=t2-t1,labels_ms=t3-t2,training_ms=t4-t3,
                 rows=len(x),inputs=len(x[0]),branch_labels=int((b>0).sum()),
                 parameters=sum(v.size for v in model[2:]),counts=np.bincount(b,minlength=len(calls)+1).tolist())
    save('training.json',dict(summary=summary,sources=p,library=library,calls=calls))
    print(summary)
