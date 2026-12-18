"""One-head attention over the previous four actions, queried by observed state."""
from language import *
from worlds import lesson
import tempfile

def vocab(lib):return [(op[0],op[2]) for t in TYPES for op in lib[t]]
def feature(states,goals):
    t=states[0][0];u=goals[0][0]
    row=[float(t==k) for k in TYPES]+[float(u==k) for k in TYPES]
    f=[0.]*10
    for s,g in zip(states,goals):
        _,v,c=s
        goal=g[1]
        f[0]+=v==goal
        f[1]+=len(g)>2 and c==g[2]
        f[2]+=t=='P' and v==c
        f[3]+=t==u
        n=len(v) if t in ('PP','SS') else 0
        f[4]+=min(n/20,1)
        f[5]+=not bool(v)
        if u=='I':
            f[6]+=n==goal;f[7]+=n<goal
            f[8]+=min(goal/20,1.)
        if u in ('PP','SS'):
            f[6]+=n==len(goal);f[7]+=n<len(goal)
            if u==t:f[8]+=len(set(v)&set(goal))/max(1,len(goal))
        f[9]+=t in ('PP','SS') and goal in v
    return row+[x/len(states) for x in f]

def dataset(lib):
    rng=random.Random(9018)
    names=vocab(lib);ids={k:i for i,k in enumerate(names)}
    samples=[]
    with tempfile.TemporaryDirectory() as tmp:
        for g,task in enumerate(['enter','ascend','linefilter','suffixfiles','localname']):
            ds=[lesson(Path(tmp)/str(g*3+i),task,i,12157+g*3+i) for i in range(3)]
            start=tuple(('P',d.start,d.start) for d in ds)
            # Generate short successful trajectories by executing candidate
            # operations. No named target or task program is supplied.
            for _ in range(850):
                x=start;seen={x};hist=[len(names)]*4;trail=[];calls=0
                for dep in range(rng.randrange(1,6)):
                    choices=lib[x[0][0]].copy()
                    rng.shuffle(choices)
                    for op in choices[:10]:
                        if op[3]=='call' and calls:continue
                        z=tuple(step(d,s,op) for s,d in zip(x,ds))
                        if None in z or z in seen:continue
                        calls+=int(op[3]=='call')
                        idx=ids[(op[0],op[2])]
                        trail.append((x,hist,idx))
                        hist=hist[1:]+[idx];x=z;seen.add(x)
                        break
                    else:break
                if not trail:continue
                # No teacher labels for the full project job.
                if x[0][0]=='I' and any(s[2]!=d.start for s,d in zip(x,ds)):continue
                goal=[visible(s,x[0][0]=='P') for s in x]
                samples.extend((feature(s,goal),h,i) for s,h,i in trail)
    return tuple(np.asarray(x,dtype='f' if i==0 else int) for i,x in enumerate(zip(*samples)))

def soft(x):
    y=np.exp(x-x.max(1,keepdims=True))
    return y/y.sum(1,keepdims=True)
def forward(x,h,params):
    w,b,e,pos,proj,c=params
    q=np.tanh(x@w+b)
    mem=e[h]+pos
    att=soft((mem*q[:,None,:]).sum(2)/4)
    hidden=q+(mem*att[:,:,None]).sum(1)
    return hidden@proj+c,(hidden,q,mem,att)
def train(lib):
    t0=ms();x,h,y=dataset(lib);t1=ms()
    rng=np.random.default_rng(50728)
    n=len(vocab(lib));f=24
    norm=lambda *dim:rng.normal(0,.16,dim).astype('f')
    params=[norm(x.shape[1],f),np.zeros(f,'f'),norm(n+1,f),norm(4,f),norm(f,n),np.zeros(n,'f')]
    mom=[np.zeros_like(v) for v in params];var=[np.zeros_like(v) for v in params]
    for k in range(1,901):
        ix=rng.integers(0,len(x),128)
        X,H=x[ix],h[ix]
        logit,(hidden,q,mem,a)=forward(X,H,params)
        err=soft(logit)
        err[np.arange(len(ix)),y[ix]]-=1;err/=len(ix)
        dh=err@params[4].T
        dp=(mem*dh[:,None,:]).sum(2)
        ds=a*(dp-(a*dp).sum(1,keepdims=True))/4
        dq=(dh+(mem*ds[:,:,None]).sum(1))*(1-q*q)
        dm=a[:,:,None]*dh[:,None,:]+ds[:,:,None]*q[:,None,:]
        de=np.zeros_like(params[2]);np.add.at(de,H,dm)
        for par,m,v,grad in zip(params,mom,var,[X.T@dq,dq.sum(0),de,dm.sum(0),hidden.T@err,err.sum(0)]):
            m*=.9;m+=.1*grad;v*=.999;v+=.001*grad**2
            par-=.007*np.sqrt(1-.999**k)/(1-.9**k)*m/(np.sqrt(v)+1e-8)
    return params,dict(features_ms=t1-t0,fit_ms=ms()-t1,rows=len(x),weights=sum(v.size for v in params))

class Policy:
    def __init__(self,lib,params):
        self.lib=lib;self.net=params
        self.ids={key:i for i,key in enumerate(vocab(lib))}
        self.start=[len(self.ids)]*4
    def ranks(self,states,goals):
        x=np.asarray([feature(s[:len(goals)],goals) for s,h in states],dtype='f')
        h=np.asarray([h for s,h in states])
        return forward(x,h,self.net)[0]
