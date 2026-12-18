"""Learn a state score on one-step examples, with a nonneural control."""
import numpy as np
from world import Bound,Mask
from tasks import generated

def features(xs,goals):
    # Use only observable shapes and overlaps. For an integer goal compare
    # a partial stream's record count with the requested number.
    group=[]
    for x,(target,n,bag,numeric) in zip(xs,goals):
        if isinstance(x,(Bound,Mask)):x=x.seq
        num=isinstance(x,int)
        if num:
            count=x
            seq=(str(x).encode()+b'\n',)
        else:
            count=len(x)
            seq=x
        scale=max(1,abs(count),abs(n))
        common=len(set(seq)&bag)
        group.append([float(num),float(count==n),float(count<n),
                      abs(count-n)/scale,common/max(1,len(bag)),common/max(1,len(seq)),
                      float(seq==target),int(bool(bag)),min(1,len(seq)/20)])
    return [float(goals[0][3])] + [sum(k)/len(k) for k in zip(*group)]

def prepare(targets):
    import io
    lines=[tuple(io.BytesIO(t)) for t in targets]
    numeric=all(len(t)<=9 and t.strip().isdigit() for t in targets)
    if numeric:return [(r,int(t),frozenset(),True) for r,t in zip(lines,targets)]
    return [(r,len(r),frozenset(r),False) for r in lines]

def generate(seed):
    # True and decoy streams use at most one operation each. Numerical
    # targets use their lengths. No multi-filter examples appear here.
    rng=np.random.default_rng(seed)
    data=[]
    labels=[]
    for i in range(180):
        raw=[generated(9000+8*i+j,9+j%4) for j in range(8)]
        inp=[x for x,_ in raw]
        opts=[inp]
        for k in range(3):
            opts.append([tuple(b for b in x if args[k] in b) for x,args in raw])
            opts.append([tuple(b for b in x if args[k] not in b) for x,args in raw])
        for f in (lambda x:x[:1],lambda x:tuple(sorted(x)),lambda x:tuple(dict.fromkeys(x)),
                  lambda x:tuple(t.lower() for t in x),lambda x:tuple(t.split()[0]+b'\n' for t in x),
                  lambda x:x[::-1],lambda x:tuple(t.split()[-1]+b'\n' for t in x)):
            opts.append([f(x) for x in inp])
        for index in rng.choice(len(opts),6,replace=False):
            y=opts[index]
            for mode in ('number','records'):
                target=prepare([str(len(s)).encode()+b'\n' if mode=='number' else b''.join(s) for s in y])
                for j in [index,int(rng.integers(len(opts))),int(rng.integers(len(opts)))]:
                    v=features(opts[j],target)
                    data.append(v)
                    # Score preservation of observable final effects.
                    labels.append(float(all(len(a)==len(b) if mode=='number' else a==b for a,b in zip(opts[j],y))))
    return np.array(data,dtype='f'),np.array(labels,dtype='f')[:,None]

def train():
    x,y=generate(781)
    rng=np.random.default_rng(511)
    p=[rng.normal(0,.3,(x.shape[1],24)).astype('f'),np.zeros(24,'f'),
       rng.normal(0,.3,(24,1)).astype('f'),np.zeros(1,'f')]
    for i in range(1500):
        ids=rng.integers(len(x),size=128)
        a,b,w,c=p
        r=x[ids]
        h=np.tanh(r@a+b)
        z=h@w+c
        d=(1/(1+np.exp(-z))-y[ids])/len(ids)
        dh=(d@w.T)*(1-h*h)
        for t,g in zip(p,[r.T@dh,dh.sum(0),h.T@d,d.sum(0)]):t-=.12*g
    return p,len(x)

def scores(vs,params):
    if params is None:
        return [v[2]-.8*v[3]-v[4] if v[0] else v[5]+.5*v[6]+v[7]-.2*v[4] for v in vs]
    a,b,w,c=params
    return (np.tanh(np.array(vs,dtype='f')@a+b)@w+c).reshape(-1).tolist()
