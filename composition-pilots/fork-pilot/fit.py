"""Train only with individual record patterns and isolated one-step examples."""
from machine import *
def init(sizes,seed):
    rng=np.random.default_rng(seed)
    params=[]
    for i,(a,b) in enumerate(zip(sizes,sizes[1:])):
        params.extend([rng.normal(0,np.sqrt((2. if i<len(sizes)-2 else 1.)/a),(a,b)).astype('f'),np.zeros(b,'f')])
    return params
def model(params,x,trace=False,encoder=False):
    layers=[x]
    for i in range(0,len(params),2):
        x=x@params[i]+params[i+1]
        if i<len(params)-2 and (not encoder or i==0):x=np.maximum(x,0)
        layers.append(x)
    return layers if trace else x
def train(sizes,x,y,seed,epochs,batch,lr,encoder=False,checkpoints=()):
    rng=np.random.default_rng(5000+seed)
    par=init(sizes,seed)
    m=[np.zeros_like(a) for a in par];v=[a.copy() for a in m]
    snapshots={}
    steps=0
    started=time.perf_counter()
    mult=sum(a*b for a,b in zip(sizes,sizes[1:]))
    macs=(3*mult-sizes[0]*sizes[1])
    assert len(x)%batch==0
    for e in range(1,epochs+1):
        for idx in rng.permutation(len(x)).reshape(-1,batch):
            steps+=1
            out=model(par,x[idx],True,encoder)
            delta=(out[-1]-y[idx])*(1/batch)
            rate=np.float32(lr*(.15+.85*(1-(e-1)/epochs))*np.sqrt(1-.999**steps)/(1-.9**steps))
            for j in range(len(sizes)-2,-1,-1):
                if j<len(sizes)-2 and (not encoder or j==0):delta*=out[j+1]>0
                dw=out[j].T@delta
                db=delta.sum(0)
                if j:delta=delta@par[j*2].T
                for k,g in ((j*2,dw),(j*2+1,db)):
                    m[k]*=.9;m[k]+=.1*g
                    v[k]*=.999;v[k]+=.001*g*g
                    par[k]-=rate*(m[k]/(np.sqrt(v[k])+1e-8))
        if e in checkpoints or e==epochs:
            t=time.perf_counter()-started
            assert all(np.isfinite(p).all() for p in par)
            snapshots[e]=([p.copy() for p in par],dict(epochs=e,updates=steps,params=sum(p.size for p in par),
                examples=e*len(x),training_macs=e*len(x)*macs,forward_macs=mult,seconds=round(t,5)))
    return snapshots
def core(p,x):
    z=model(p,x,True,True)[-2]
    mu=z.mean(0)
    sd=np.sqrt(((z-mu)**2).mean())
    return (z-mu)/sd,mu,sd

def generate(seed):
    data=load()
    sensor=data['sensor']
    specs=[16,64,16,8]
    parent,pcost=train(specs,sensor,BITS,seed,600,256,.007,True)[600]
    trained,mu,sd=core(parent,sensor)
    rand0=init(specs,seed)
    random,rm,rs=core(rand0,sensor)
    assert (np.sign(model(parent,sensor,encoder=True))==BITS).all()
    codes={'shared':trained,'random':random,'sensor':sensor,'bits':np.tile(BITS,(1,2))}
    tensors={};costs={'parent':pcost}
    def put(key,par):
        for j,p in enumerate(par):tensors[key+'_'+str(j)]=p
    put('parent',parent)
    tensors.update(mean=mu,scale=sd,random_mean=rm,random_scale=rs)
    tags=np.eye(3,dtype='f')
    for name,table in codes.items():
        tensors['code_'+name]=table
        allx=[];ally=[]
        for k,tr in enumerate(data['triples']):
            a,b,c=tr.T
            x=np.hstack((table[a],table[b]));y=table[c]
            allx.append(np.hstack((x,np.tile(tags[k],(len(x),1)))))
            ally.append(y)
            weights,cost=train([32,96,96,16],x,y,seed*100+k,120,256,.003)[120]
            key=name+str(k)
            put(key,weights);costs[key]=cost
        print(seed,name,round(sum(costs[name+str(k)]['seconds'] for k in range(3)),2),flush=True)
        if name not in ['sensor','shared']:continue
        for width in ([96,180] if name=='sensor' else [96]):
            variants=train([35,width,width,16],np.vstack(allx),np.vstack(ally),seed*100+4,120,256,.003,False,(40,) if width==180 else ())
            for epoch,(par,cost) in variants.items():
                key=f'joint_{name}_{width}_{epoch}'
                put(key,par);costs[key]=cost
    np.savez(ROOT/f'weights-{seed}.npz',**tensors)
    save(f'cost-{seed}.json',costs)
    print(seed,'complete',round(sum(x['seconds'] for k,x in costs.items() if not k.endswith('_40')),3),flush=True)
if __name__=='__main__':
    import sys
    for seed in (map(int,sys.argv[1:]) if len(sys.argv)>1 else SEEDS):generate(seed)
