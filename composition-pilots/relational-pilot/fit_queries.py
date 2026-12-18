"""Generate only two-property practice questions. Select programs on small examples."""
from world import ROOT,make,truth,np
from algebra import table,FIELDS,predict
from solve import stats,fit,perf_counter
import sys,json
sys.path.insert(0,str(ROOT.parent/'fork-pilot'))
from fit import train
MODES=('random','corr','mi','greedy','neural')
def practice():
    start=perf_counter()
    rng=np.random.default_rng(731015)
    inp=[]
    out=[]
    for case in range(48):
        X=table([make(case,i,0) for i in range(8)])
        for j in range(48):
            a,b=rng.choice(len(X),2,replace=False)
            A,B=X[a],X[b]
            y=[A&B,A|B,A&~B][j%3]
            if rng.random()<.5:y=~y
            idx=np.r_[[a,b],rng.choice(np.setdiff1d(np.arange(len(X)),[a,b]),6,replace=False)]
            inp.append(stats(X,y)[idx])
            out.extend([1,1,0,0,0,0,0,0])
    x=np.vstack(inp).astype('f')
    y=np.asarray(out,'f')[:,None]
    gen=perf_counter()-start
    p,log=train([4,24,24,1],x,y,7125,32,128,.004)[32]
    np.savez(ROOT/'net.npz',**{f'w{i}':a for i,a in enumerate(p)})
    return p,dict(practice_setup_seconds=gen,**log)

def main():
    net,metrics=practice()
    print('practice',metrics,flush=True)
    results=[]
    for task in range(64):
        worlds=[make(task,i,1) for i in range(8)]
        t=perf_counter()
        X=table(worlds)
        elapsed=perf_counter()-t
        permutation=np.random.default_rng(56911+task).permutation(len(X))
        for parity in ([False,True] if task<16 else [False]):
            y=np.concatenate([truth(w,parity) for w in worlds])
            for mode in np.roll(MODES,task%len(MODES)):
                r=fit(str(mode),X[permutation],y,net)
                r['chosen']=[int(permutation[i]) for i in r['chosen']]
                if r['chosen']:
                    assert np.array_equal(predict(X,r['chosen'],r['code']),y)
                r.update(mode=str(mode),task=task,policy='parity' if parity else 'recall',
                         construction=elapsed)
                results.append(r)
        if task%8==7:print(task+1,'tasks',flush=True)
    (ROOT/'choices.json').write_text(json.dumps(dict(metrics=metrics,items=results),indent=1)+'\n')
if __name__=='__main__':main()
