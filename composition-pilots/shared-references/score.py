"""Evaluate paired queries with the same underlying board. No PyTorch or model downloads."""
from cases import *
import csv

def train(x,y):
    t=time.perf_counter()
    data=x.reshape(-1,270).astype('d')
    y=(y.ravel()==0).astype('d')
    mean=data.mean(0)
    scale=np.maximum(data.std(0),1e-6)
    a=np.column_stack(((data-mean)/scale,np.ones(len(data))))
    w=np.zeros(a.shape[1])
    for _ in range(20):
        p=1/(1+np.exp(-np.clip(a@w,-50,50)))
        h=(a.T*(p*(1-p)))@a+np.eye(len(w))
        grad=a.T@(p-y)+w
        w-=np.linalg.solve(h,grad)
    coef=w[:-1]/scale
    return np.r_[coef,w[-1]-mean@coef],round(time.perf_counter()-t,6)

def load(split,mode):
    with np.load(ROOT/(split+'-'+mode+'.npz')) as f:return f['features'],f['raw']

def truth(boards):
    return np.array([[p['mention'] for p in b['prompts']] for b in boards])
def match(keys,boards):
    src=np.array([[b['source'][k] for k in b['pair']] for b in boards])
    dst=np.array([b['gallery'] for b in boards])
    sims=keys[src]@keys[dst].transpose(0,2,1)
    assert np.allclose(sims.argmax(-1),3-sims[:,:,::-1].argmax(-1))
    return sims
def summary(mask):
    return dict(joint=int(mask.all(1).sum()),n=len(mask),joint_pct=round(mask.all(1).mean()*100,3),
                single_pct=round(mask.mean()*100,3))
def compare(x,y):
    d=x.all(1).astype(int)-y.all(1)
    rng=np.random.default_rng(98)
    boot=d[rng.integers(len(d),size=(10000,len(d)))].mean(1)*100
    return dict(pp=round(d.mean()*100,3),wins=int((d>0).sum()),losses=int((d<0).sum()),
                interval=np.round(np.percentile(boot,[2.5,97.5]),3).tolist())
def score():
    tr=get('train.json')
    te=get('test.json')
    r=np.arange(len(te))[:,None]
    y=truth(te)
    assert np.all(y[:,::2]+y[:,1::2]==1)
    goals=np.array([b['correct'] for b in te])
    correct=goals[r,y]
    x0,z0=load('test','name')
    x1,z1=load('test','photo')
    xb,_=load('test','blank')
    w0,t0=train(load('train','name')[0],truth(tr))
    w1,t1=train(load('train','photo')[0],truth(tr))
    np.savez(ROOT/'pointer.npz',names=w0,photos=w1)
    def pointer(x,w):return (x@w[:-1]+w[-1]<0).astype(int)
    roles={'name':pointer(x0,w0),'photo':pointer(x1,w0),'blank':pointer(xb,w0),
           'photo_fit':pointer(x1,w1),'name_raw':(z0<0).astype(int),'photo_raw':(z1<0).astype(int),
           'first':np.zeros_like(y),'perfect_role':y}
    (keys,labels)=readvision()[1]
    rand,yr=readvision(False)[1]
    assert np.array_equal(labels,yr)
    scores=match(keys,te)
    links=scores.argmax(-1)
    control=match(rand,te).argmax(-1)
    rng=np.random.default_rng(117)
    src=np.array([b['source'] for b in te])
    pair=np.array([b['pair'] for b in te])
    decoy=np.array([rng.permutation(4) for b in te])
    gallery=np.array([b['gallery'] for b in te])
    for b in te:
        ss=labels[b['source']]
        assert len(set(ss))==4
        assert np.array_equal(labels[b['gallery']][b['correct']],ss[b['pair']])
    wrong=(keys[src[r,decoy[r,pair]]]@keys[gallery].transpose(0,2,1)).argmax(-1)
    choices={m:links[r,v] for m,v in roles.items()}
    choices.update(random_vision=control[r,roles['name']],shuffled=wrong[r,roles['name']],swapped=links[r,1-roles['name']])
    ok={m:v==correct for m,v in choices.items()}
    out={'fit_seconds':[t0,t1],'trained_parameters':len(w0),'visual_lookup':summary(links==goals)}
    for split,idx in [('familiar',slice(0,2)),('new',slice(2,4))]:
        metrics={}
        for m,res in ok.items():
            a=summary(res[:,idx])
            if m in roles:
                a['role_pct']=round(float((roles[m][:,idx]==y[:,idx]).mean()*100),3)
            metrics[m]=a
        alt=goals[r,1-y]
        metrics['swap_diagnostics']=dict(retarget_pct=round((choices['swapped'][:,idx]==alt[:,idx]).mean()*100,3),
            changed_pct=round((choices['swapped'][:,idx]!=choices['name'][:,idx]).mean()*100,3))
        out[split]=metrics
        out[split+'_paired']={m:compare(ok['name'][:,idx],ok[m][:,idx]) for m in ('blank','photo','photo_fit','name_raw','shuffled','random_vision')}
    out['all_four']={m:summary(res) for m,res in ok.items()}
    out['by_pattern']={str(j):{m:summary(ok[m][np.array([b['prompts'][2]['pattern']==j for b in te]),2:]) for m in roles}
                   for j in range(len(NOVEL))}
    save('results.json',out)
    with (ROOT/'predictions.csv').open('w',newline='') as f:
        writer=csv.writer(f)
        writer.writerow(['board','split','question','text','correct_mention','correct_position']+list(choices)+[m+'_mention' for m in roles])
        for i,b in enumerate(te):
            for j,p in enumerate(b['prompts']):
                writer.writerow([i,'new' if j>1 else 'familiar',j,p['question'],y[i,j],correct[i,j]]+
                               [v[i,j] for v in choices.values()]+[v[i,j] for v in roles.values()])
    np.savez(ROOT/'visual-links.npz',score=scores,random=control,shuffled=wrong,targets=goals)
    for m in choices:
        print(m,[(out[s][m]['joint'],out[s][m]['single_pct'],out[s][m].get('role_pct')) for s in ('familiar','new')])
    print('name minus photo',out['new_paired']['photo'])
    print('name minus blank',out['new_paired']['blank'])
    print('visual',out['visual_lookup'])
if __name__=='__main__':score()
