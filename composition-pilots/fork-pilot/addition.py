"""Incremental training with matched learning curves, including a hybrid that avoids retraining."""
from fit import *
from evaluate import params
import sys
BUDGETS=(4,8,16,32,64,120)
JOINT={96:'joint_sensor_96_120',180:'joint_sensor_180_40'}
TAGS=np.eye(4,dtype='f')
def operator(k,x,u):
    if k!=3:return op(k,x,u)
    return np.unpackbits(np.array(x,dtype=np.uint8).reshape(-1,1),axis=1)@((1<<np.arange(8)))^u

def programs(r,n,mixed,pools):
    if mixed:
        raw=np.tile([0,1,2,3,3,0],(n,1))
        raw[:,5]=r.integers(3,size=n)
        ords=np.stack([r.permutation(x) for x in raw])
    else:
        ords=np.stack([np.r_[r.permutation(3),r.permutation(3)] for _ in range(n)])
    h=[r.integers(256,size=n)];ctrl=[]
    for which in ords.T:
        u=pools[which,h[-1],r.integers(pools.shape[-1],size=n)]
        z=np.empty(n,int)
        for k in range(4):
            use=which==k
            z[use]=operator(k,h[-1][use],u[use])
        h.append(z);ctrl.append(u)
    return np.stack(h,1),ords,np.stack(ctrl,1)

def generate():
    data=load()
    r=np.random.default_rng(23087)
    x=VAL.repeat(16);u=r.random((256,256)).argsort(1)[:,:16].ravel()
    tr=np.concatenate([data['triples'],np.stack((x,u,operator(3,x,u)),1)[None,:,:]])
    excl=np.zeros((4,256,256),bool)
    for k,(xx,uu,yy) in enumerate(tr.transpose(0,2,1)):excl[k,xx,uu]=True
    old=(data['states'][:,:7],data['orders'][:,:6],data['controls'][:,:6])
    available=(r.random(excl.shape)+excl*2).argsort(2)[:,:,:240]
    fresh=programs(r,2400,True,available)
    for states,orders,controls in (old,fresh):
        excl[orders,states[:,:-1],controls]=True
    assert (~excl).sum(2).min()>64
    dev=(r.random(excl.shape)+excl*2).argsort(2)[:,:,:64]
    sets=[old,fresh,programs(r,600,False,dev),programs(r,600,True,dev)]
    arrays={'tr':tr}
    for ix,d in enumerate(sets):
        for label,arr in zip('sou',d):arrays[label+str(ix)]=arr
    np.savez(ROOT/'additional.npz',**arrays)

def test(ops,table,program):
    s,o,u=program
    h=table[s[:,0]]
    for j in range(6):
        z=np.empty_like(h)
        for k in range(4):
            sel=o[:,j]==k
            if not sel.any():continue
            inp=np.hstack((h[sel],table[u[sel,j]]))
            p=ops[k]
            if p[0].shape[0]==36:inp=np.hstack((inp,np.tile(TAGS[k],(len(inp),1))))
            z[sel]=model(p,inp)
        assert np.isfinite(z).all()
        h=z
    return np.argmax(h@table.T-.5*(table**2).sum(1),axis=1)

def expand(weights,width):
    par=[a.copy() for a in params(weights,JOINT[width])]
    par[0]=np.vstack([par[0],np.zeros((1,width),'f')])
    return par

def learn(p,features,targets,seed,replay,lr):
    rng=np.random.default_rng(seed+4123)
    m=[np.zeros_like(a) for a in p];v=[a.copy() for a in m]
    width=p[0].shape[1];nin=p[0].shape[0]
    per=2*nin*width+3*width*(width+16)
    elapsed=0
    for block in range(1,121):
        t=time.perf_counter()
        nold=int(replay*4096)
        inds=np.r_[rng.permutation(4096*3)[:nold],4096*3+rng.permutation(4096)[:4096-nold]]
        rng.shuffle(inds)
        for tstep,idx in enumerate(inds.reshape(16,256),start=16*(block-1)+1):
            out=model(p,features[idx],True)
            dz=(out[-1]-targets[idx])/256
            rate=np.float32(lr*np.sqrt(1-.999**tstep)/(1-.9**tstep))
            for j in range(2,-1,-1):
                if j<2:dz*=out[j+1]>0
                dw=out[j].T@dz;db=dz.sum(0)
                if j:dz=dz@p[j*2].T
                for a,g in ((2*j,dw),(2*j+1,db)):
                    m[a]*=.9;m[a]+=.1*g
                    v[a]*=.999;v[a]+=.001*g*g
                    p[a]-=rate*(m[a]/(np.sqrt(v[a])+1e-8))
        elapsed+=time.perf_counter()-t
        if block in BUDGETS:
            yield dict(block=block,examples=block*4096,old_examples=nold*block,seconds=round(elapsed,6),macs=per*block*4096)

def experiment(seed):
    data=load('additional.npz')
    sets=[tuple(data[l+str(i)] for l in 'sou') for i in range(4)]
    gold=[z[0][:,-1] for z in sets]
    weights=load(f'weights-{seed}.npz')
    tables={name:weights['code_'+name] for name in ('sensor','shared')}
    variants={};saved={};preds={}
    def inputs(name,joint):
        x,u,y=data['tr'].reshape(-1,3).T
        table=tables[name]
        features=np.hstack((table[x],table[u]))
        if joint:features=np.hstack((features,TAGS[np.arange(len(x))//4096]))
        return features,table[y]
    def check(key,oldname,table,ops,par,metrics):
        if key in saved:return
        history=variants.setdefault(key,dict(original=oldname,curve=[]))['curve']
        dev=[float((test(ops,table,sets[i])==gold[i]).mean()) for i in (2,3)]
        qualified=dev[0]>=.99 and dev[1]>=.95
        history.append(dict(**metrics,development=dev,qualified=qualified))
        if qualified or metrics['block']==BUDGETS[-1]:
            saved[key]=[a.copy() for a in par]
            preds[key]=np.stack([test(ops,table,sets[i]) for i in range(2)])
    for name in ['shared','sensor']:
        p=init([32,96,96,16],seed*100+3)
        old=[params(weights,name+str(k)) for k in range(3)]
        for cost in learn(p,*inputs(name,False),seed,0,.003):
            check(name,name,tables[name],old+[p],p,cost)
            if name=='sensor':
                for w in JOINT:
                    check('hybrid'+str(w),JOINT[w],tables[name],[expand(weights,w)]*3+[p],p,cost)
            if name in saved and (name=='shared' or all('hybrid'+str(w) in saved for w in JOINT)):break
    xy=inputs('sensor',True)
    for w in JOINT:
        for frac in (0,.5,.75):
            key=f'joint{w}_{int(100*frac)}'
            p=expand(weights,w)
            for cost in learn(p,*xy,seed,frac,.001):
                check(key,JOINT[w],tables['sensor'],[p]*4,p,cost)
                if key in saved:break
    p=init([36,180,180,16],seed*100+4)
    for cost in learn(p,*xy,seed,.75,.003):
        check('rebuild',JOINT[180],tables['sensor'],[p]*4,p,cost)
        if 'rebuild' in saved:break
    np.savez(ROOT/f'new-{seed}.npz',**{k+'_'+str(i):v for k,pars in saved.items() for i,v in enumerate(pars)})
    np.savez(ROOT/f'new-predictions-{seed}.npz',**preds)
    save(f'new-costs-{seed}.json',variants)
    print('completed',seed,{k:v['curve'][-1]['block'] for k,v in variants.items()},flush=True)
if __name__=='__main__':
    generate()
    for s in SEEDS:experiment(s)
