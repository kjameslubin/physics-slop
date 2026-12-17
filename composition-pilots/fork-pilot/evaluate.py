"""Decode only for evaluation except in the separately reported snap condition."""
from fit import *
import csv
TAGS=np.eye(3,dtype='f')
BRIDGE_SIZES=(8,16,32,64,256)
ARMS=['shared','random','sensor','bits','independent']+['map'+str(n) for n in BRIDGE_SIZES]+[
      'joint_sensor_96_120','joint_sensor_180_40','joint_sensor_180_120','joint_shared_96_120','shuffled','no_change']
def params(weights,key):
    return [weights[key+'_'+str(j)] for j in range(6)]
def decode(y,table):
    return np.argmax(y@table.T-(table*table).sum(1)*.5,axis=1)
def mappings(tables,picks):
    results={}
    for i,src in enumerate(tables):
        for j,tgt in enumerate(tables):
            if i==j:continue
            x=np.column_stack((src[picks],np.ones(len(picks))))
            y=tgt[picks].astype('d')
            m=np.linalg.lstsq(x,y,rcond=1e-6)[0].astype('f')
            assert np.isfinite(m).all()
            results[i,j]=m
    return results

def slots(group,key):
    if key=='shuffled':key='shared'
    if key.startswith('joint_'):
        source=key.split('_')[1]
        return [group[0]['code_'+source]]*3,[params(group[0],key)]*3
    if key=='independent' or key.startswith('map'):
        return [a['code_shared'] for a in group],[params(group[k],'shared'+str(k)) for k in range(3)]
    return [group[0]['code_'+key]]*3,[params(group[0],key+str(k)) for k in range(3)]
def run(data,group,key,snap):
    order=data['orders']
    controls=data['controls']
    n,length=order.shape
    if key=='no_change':return np.repeat(data['states'][:,0:1],length,1),0,0
    tables,experts=slots(group,key)
    start=time.perf_counter()
    maps=mappings(tables,data['anchors'][:int(key[3:])]) if key.startswith('map') else None
    bridge_time=time.perf_counter()-start
    joint=key.startswith('joint_')
    different=key=='independent' or maps is not None
    out=np.zeros((n,length),dtype=np.int16)
    h=np.zeros((n,16),dtype='f')
    start=time.perf_counter()
    for step in range(length):
        z=np.empty_like(h)
        for k in range(3):
            take=np.where(order[:,step]==k)[0]
            if step==0:
                x=tables[k][data['states'][take,0]]
            elif snap and maps is None:
                # Decode the previous prediction in its native interface, never a simulator label.
                x=tables[k][out[take,step-1]]
            elif maps is None:
                x=h[take]
            else:
                x=h[take].copy()
                for old in range(3):
                    if old==k:continue
                    sel=np.where(order[take,step-1]==old)[0]
                    previous=tables[old][out[take[sel],step-1]] if snap else x[sel]
                    mat=maps[old,k]
                    x[sel]=previous@mat[:-1]+mat[-1]
                if snap:
                    same=np.where(order[take,step-1]==k)[0]
                    x[same]=tables[k][out[take[same],step-1]]
            inp=np.hstack((x,tables[k][controls[take,step]]))
            if joint:inp=np.hstack((inp,np.tile(TAGS[k],(len(take),1))))
            z[take]=model(experts[k],inp)
        assert np.isfinite(z).all()
        if different:
            for k in range(3):
                take=np.where(order[:,step]==k)[0]
                out[take,step]=decode(z[take],tables[k])
        else:
            out[:,step]=decode(z,tables[0])
        h=z
        if step==0 and key=='shuffled':
            h=np.roll(h,1,axis=0)
            if snap:
                out[:,0]=np.roll(out[:,0],1)
    return out,bridge_time,time.perf_counter()-start

def cost(seedkey,costs):
    if seedkey=='no_change':return np.zeros(5)
    key='shared' if seedkey in ['independent','shuffled'] or seedkey.startswith('map') else seedkey
    records=[costs[key]] if key.startswith('joint') else [costs[key+str(i)] for i in range(3)]
    if key in ['shared','joint_shared_96_120']:
        records+=[costs['parent']]
    names=['params','examples','training_macs','seconds','updates']
    return np.array([sum(e[n] for e in records) for n in names])

def collect():
    data=load()
    models=[load(f'weights-{s}.npz') for s in SEEDS]
    costs=[json.loads((ROOT/f'cost-{s}.json').read_text()) for s in SEEDS]
    records=[];pred={}
    for i,seed in enumerate(SEEDS):
        group=[models[(i+j)%len(models)] for j in range(3)]
        for snap in (False,True):
            for name in ARMS:
                if snap and name in ('no_change','shuffled'):continue
                if snap and name.startswith('map'):continue
                key=('snap_' if snap else '')+name
                output,fit_time,secs=run(data,group,name,snap)
                pred.setdefault(key,[]).append(output)
                par,n,macs,training,updates=cost(name,costs[i])
                row=dict(seed=seed,arm=key,params_trained=int(par),examples=int(n),
                      macs=int(macs),build_seconds=round(training,6),updates=int(updates),
                      map_seconds=round(fit_time,6) if name.startswith('map') else 0,eval_seconds=round(secs,6))
                right=output==data['states'][:,1:]
                for level in LEVELS:
                    row['step'+str(level)]=int(right[:,level-1].sum())
                row['all6']=int(right[:,:6].all(1).sum())
                records.append(row)
        print('scored',seed,flush=True)
    pred={k:np.array(v) for k,v in pred.items()}
    np.savez_compressed(ROOT/'predictions.npz',**pred)
    with (ROOT/'scores.csv').open('w',newline='') as f:
        writer=csv.DictWriter(f,fieldnames=records[0].keys())
        writer.writeheader()
        writer.writerows(records)
    return data,pred,records

def stats(data,pred,rows):
    correct={k:v==data['states'][None,:,1:] for k,v in pred.items()}
    result={};base=correct['shared'][:,:,5]
    samples=np.random.default_rng(2345).integers(N,size=(3000,N))
    for k,success in correct.items():
        vals=[r for r in rows if r['arm']==k]
        costs={n:round(float(np.mean([float(r[n]) for r in vals])),6) for n in ('macs','examples','build_seconds','eval_seconds','map_seconds','params_trained')}
        pct=np.round(success.mean((0,1))*100,4)
        per_seed=np.round(success[:,:,5].mean(1)*100,3)
        delta=base.astype(int)-success[:,:,5]
        interval=np.percentile(100*delta.mean(0)[samples].mean(1),[2.5,97.5]).round(3)
        result[k]=dict(curve=pct.tolist(),seed6=per_seed.tolist(),all6=float(100*success[:,:,:6].all(2).mean()),
                    shared_minus_6pp=round(float(delta.mean()*100),4),paired_board_ci=interval.tolist(),**costs)
        print(k,' '.join(f'{pct[l-1]:.2f}' for l in LEVELS),per_seed,round(costs['macs']/1e9,1),round(costs['build_seconds'],2))
    save('results.json',result)
if __name__=='__main__':stats(*collect())
