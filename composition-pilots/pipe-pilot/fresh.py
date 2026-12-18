"""Fresh programs. All primitive triples are outside their training sets."""
from check import *
from machine import op

def examples():
    rng=np.random.default_rng(285041)
    n=4096
    order=np.concatenate([np.argsort(rng.random((n,3)),axis=1) for j in range(4)],axis=1)
    available=np.ones((3,256,256),dtype=bool)
    for k,examples in enumerate(data['triples']):
        available[k,examples[:,0],examples[:,1]]=False
    opts=np.nonzero(available)[2].reshape(3,256,240)
    states=[rng.integers(256,size=n)]
    controls=[]
    for row in order.T:
        prev=states[-1]
        u=opts[row,prev,rng.integers(240,size=n)]
        assert available[row,prev,u].all()
        states.append(np.choose(row,[op(j,prev,u) for j in range(3)]))
        controls.append(u)
    return dict(orders=order,controls=np.stack(controls,axis=1),states=np.stack(states,axis=1))

if __name__=='__main__':
    new=examples()
    records=[]
    weights=[load(f'weights-{s}.npz') for s in SEEDS]
    interfaces={(i,key):Endpoint(w['code_'+key]) for i,w in enumerate(weights) for key in ('shared','bits','sensor')}
    for b in ('shared','sensor','bits'):
        for protocol in ('anchors','soft','typed','id'):
            score=[]
            for i in range(5):
                parts=[((i+j)%5,key) for j,key in enumerate(['shared',b,'shared'])]
                ports=[interfaces[u] for u in parts]
                nets=[params(weights[m],key+str(k)) for k,(m,key) in enumerate(parts)]
                pred=run(ports,nets,protocol,new)
                hits=int((pred[:,-1]==new['states'][:,-1]).sum())
                score.append(hits)
                records.append(dict(middle=b,protocol=protocol,seed=SEEDS[i],hits=hits,n=len(pred)))
            print(b,protocol,score,sum(score),round(sum(score)/20480*100,3))
    with (OUT/'fresh.csv').open('w',newline='') as f:
        w=csv.DictWriter(f,fieldnames=records[0])
        w.writeheader()
        w.writerows(records)
