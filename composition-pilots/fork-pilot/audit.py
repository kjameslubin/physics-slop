"""Independent transition logic and checkpoint replay, with a longer-branch sensitivity check."""
from machine import *
import csv
def refop(o,s,c):
    x=[(s>>j)&1 for j in range(8)]
    y=[(c>>j)&1 for j in range(8)]
    if o==0:z=([x[-1]]+x[:-1]) if y[0] else (x[1:]+[x[0]])
    if o==1:z=[a^b for a,b in zip(x,y)]
    if o==2:
        z=x.copy()
        for i in (0,2,4,6):
            if y[i]:z[i:i+2]=[x[i+1],x[i]]
    if o==3:z=[x[7-j]^y[j] for j in range(8)]
    return sum(int(b)<<j for j,b in enumerate(z))
def verify_transitions(sets):
    seen=set()
    for states,orders,controls in sets:
        for x,k,u,z in zip(states[:,:-1].ravel(),orders.ravel(),controls.ravel(),states[:,1:].ravel()):
            t=(int(k),int(x),int(u))
            assert refop(*t)==z
            seen.add(t)
    return seen

def run(program,table,layers,splice=False):
    states,orders,ctrl=program
    h=table[states[:,0]].copy()
    hist=[]
    for j in range(orders.shape[1]):
        new=np.zeros_like(h)
        for a,p in enumerate(layers):
            use=orders[:,j]==a
            if use.sum()==0:continue
            x=np.column_stack([h[use],table[ctrl[use,j]]])
            if len(p[0])>32:
                m=np.zeros((len(x),len(p[0])-32),'f')
                m[:,a]=1
                x=np.column_stack([x,m])
            for ix in (0,2,4):
                x=np.dot(x,p[ix])+p[ix+1]
                if ix!=4:np.clip(x,0,None,out=x)
            new[use]=x
        assert np.isfinite(new).all()
        h=new
        if splice and j==2:h=np.roll(h,1,axis=0)
        decoded=np.argmin((table**2).sum(1)[None,:]-2*np.dot(h,table.T),axis=1)
        hist.append(decoded)
    return np.stack(hist,1)
def getp(f,key):return [f[key+'_'+str(j)] for j in range(6)]
def main():
    d=load()
    add=load('additional.npz')
    conf=load('confirmation.npz')
    checktrain=set()
    for k,ts in enumerate(add['tr']):
        for x,u,y in ts:
            assert refop(k,int(x),int(u))==y
            checktrain.add((k,int(x),int(u)))
    old=(d['states'],d['orders'],d['controls'])
    def arr(group,j):return tuple(group[k+str(j)] for k in 'sou')
    t1=verify_transitions([old,arr(add,1)])
    dev=verify_transitions([arr(add,2),arr(add,3)])
    new=[arr(conf,j) for j in range(2)]
    t2=verify_transitions(new)
    addition_test=verify_transitions([arr(add,0),arr(add,1)])
    assert len(checktrain)==4*4096
    assert not (checktrain&(t1|dev|t2) or t2&(t1|dev) or addition_test&dev)
    assert (np.sum(conf['o1']==3,axis=1)==2).all()
    assert all(len(set(row))==4 for row in conf['o1'])
    selections=json.loads((ROOT/'selected.json').read_text())
    oldout=load('predictions.npz')
    audit={};extended=[];replayed=0;donor=[]
    for si,seed in enumerate(SEEDS):
        f=load(f'weights-{seed}.npz')
        core=f['code_shared'];raw=f['code_sensor']
        assert np.allclose(raw,d['sensor']) and len(np.unique(raw,axis=0))==256
        w=getp(f,'parent')
        code=np.maximum(raw@w[0]+w[1],0)@w[2]+w[3]
        assert np.allclose((code-f['mean'])/f['scale'],core)
        assert (np.sign(code@w[4]+w[5])==BITS).all()
        for typ in ('shared','sensor','random','bits'):
            fun=[getp(f,typ+str(k)) for k in range(3)]
            y=run(old,f['code_'+typ],fun)
            assert (y==oldout[typ][si]).all()
            replayed+=y.size
            if typ=='shared':
                alt=run(tuple(t[:,:7] if ix==0 else t[:,:6] for ix,t in enumerate(old)),core,fun,True)
                expected=np.roll(old[0][:,3],1)
                for col in [3,4,5]:
                    expected=np.array([refop(int(k),int(x),int(u)) for k,x,u in zip(old[1][:,col],expected,old[2][:,col])])
                donor.append([int((alt[:,-1]==expected).sum()),int((alt[:,-1]!=y[:,5]).sum())])
        original=getp(f,'joint_sensor_180_40')
        orig=run(new[0],raw,[original]*3)[:,-1]
        for family,key in selections.items():
            par=getp(load(f'checkpoint-{key}.npz'),f'w{si}')
            ops=[original]*3+[par] if family=='append' else [par]*4
            for b,program in enumerate(new):
                out=run(program,raw,ops)[:,-1]
                assert (out==conf[family][si,b]).all()
                replayed+=len(out)
                if family=='append' and b==0:assert np.array_equal(orig,out)
        # Exploratory sensitivity only. This branch was already fixed in the earlier experiment.
        prev=load(f'new-{seed}.npz')
        p=getp(prev,'hybrid180')
        out=run(new[1],raw,[original]*3+[p])[:,-1]
        extended.append(int((out==new[1][0][:,-1]).sum()))
    audit['unique_transitions']=dict(train=len(checktrain),initial_test=len(t1),development=len(dev),confirmation=len(t2),confirmation_overlap=0,training_overlap=0,addition_test_dev_overlap=0,initial_steps7to12_dev_overlap=len(t1&dev))
    audit['predictions_replayed']=replayed
    audit['swap_after_three']=donor
    audit['longer_branch_mixed_correct']=extended
    audit['longer_branch_mixed_pct']=float(np.mean(extended)/24)
    diff=(conf['append'][:,1]==conf['s1'][:,-1]).astype(int)-(conf['replay'][:,1]==conf['s1'][:,-1])
    sample=np.random.default_rng(431).integers(N,size=(5000,N))
    audit['append_minus_replay_mixed_pp']=float(100*diff.mean())
    audit['append_minus_replay_board_interval']=np.percentile(100*diff.mean(0)[sample].mean(1),[2.5,97.5]).round(3).tolist()
    save('audit.json',audit)
    with (ROOT/'programs.csv').open('w',newline='') as fp:
        wr=csv.writer(fp)
        wr.writerow(['suite','id','start','operators','controls','states_after_steps','target']+[f'{family}_{s}' for family in selections for s in SEEDS])
        for a,program in enumerate(new):
            states,o,u=program
            for i in range(N):
                wr.writerow([('old','mixed')[a],i,states[i,0],''.join('ABCD'[k] for k in o[i]),' '.join(map(str,u[i])),' '.join(map(str,states[i,1:])),states[i,-1]]+
                    [conf[family][si,a,i] for family in selections for si in range(len(SEEDS))])
    print(audit)
if __name__=='__main__':main()
