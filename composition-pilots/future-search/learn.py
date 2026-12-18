"""Estimate continuation success and discounted success. No test-family data."""
from solve import *
from collections import defaultdict

def train(x,y,seed=356):
    rng=np.random.default_rng(seed)
    mean=x.mean(0); std=np.maximum(.1,x.std(0))
    u=(x-mean)/std
    a=rng.normal(0,.21,(x.shape[1],32)).astype('f')
    b=np.zeros(32,'f')
    w=rng.normal(0,.2,(32,2)).astype('f')
    c=np.zeros(2,'f')
    params=[a,b,w,c]
    m=[np.zeros_like(t) for t in params]
    v=[np.zeros_like(t) for t in params]
    for step in range(1,601):
        ids=rng.integers(0,len(y),size=96)
        batch=u[ids]
        h=np.tanh(batch@a+b)
        logits=h@w+c
        g=(1/(1+np.exp(-logits))-y[ids])/len(ids)
        dh=(g@w.T)*(1-h*h)
        for param,grad,m1,v1 in zip(params,[batch.T@dh,dh.sum(0),h.T@g,g.sum(0)],m,v):
            m1*=.9;m1+=.1*grad
            v1*=.999;v1+=.001*grad**2
            param-=.004*np.sqrt(1-.999**step)/(1-.9**step)*m1/(np.sqrt(v1)+1e-8)
    return [mean,std,*params]

def auc(y,p):
    diff=p[y==1,None]-p[None,y==0]
    return float(((diff>0)+.5*(diff==0)).mean())

def main():
    rows=[json.loads(s) for s in (ROOT/'branches.jsonl').read_text().splitlines()]
    x=np.array([r['inputs'] for r in rows],dtype='f')
    y=np.array([[r['success'],r['reward']] for r in rows],dtype='f')
    # Fixed split by history task, diagnostic only. All rows then enter the fit.
    dev=np.array([int(r['task'].split('.')[-1])%4==0 for r in rows])
    start=ms()
    check=train(x[~dev],y[~dev])
    prob=neural(x[dev],check)
    labels=y[dev,0]
    report=dict(check_n=int(dev.sum()),positives=int(labels.sum()),
                auc=auc(labels,prob[:,0]),heuristic_auc=auc(labels,np.array([review(v) for v in x[dev].tolist()])),
                brier=float(((labels-prob[:,0])**2).mean()),
                constant_brier=float(((labels-y[~dev,0].mean())**2).mean()),
                check_ms=ms()-start)
    start=ms()
    params=train(x,y)
    report.update(training_ms=ms()-start,trained_parameters=sum(t.size for t in params[2:]))
    np.savez(ROOT/'policy.npz',*params)
    collisions=defaultdict(set)
    for r in rows:collisions[tuple(r['inputs'])].add(r['success'])
    report['ambiguous_features']=sum(len(v)>1 for v in collisions.values())
    report['distinct_features']=len(collisions)
    report['old_exact_rule_hits']=int(sum((v[2 if v[0] else 7]==1)==bool(r['success']) for v,r in zip(x,rows)))
    save('training.json',report)
    print(report)
if __name__=='__main__':main()
