"""Exploratory matched training control. Replace synthetic teacher targets with exact labels."""
from tasks import SEEDS,draw,target,encode
from learner import DIR,Library,Cost,fit_dense,model,np
from score import writecsv,BASE

def run(s):
    data=draw(s)
    lib=Library(dict(np.load(BASE/f'weights-{s}.npz')))
    x=encode(lib,data['aux'])
    stored=np.load(DIR/f'models-{s}.npz')
    par={}
    for t in ('teacher','E','F'):
        task='E' if t=='teacher' else t
        y=lib.run((0,5,2),x,Cost()) if t=='teacher' else lib.z[target(t,data['aux'])]
        p,c=fit_dense(x,y,s*10000+132,True)
        if t=='teacher':
            for i,a in enumerate(p):
                assert np.allclose(a,stored[f'student_{i}'],rtol=1e-5,atol=1e-6)
        else:
            par.update({f'{task}_{i}':a for i,a in enumerate(p)})
        def predict(rows):
            return lib.decode(model(p,np.hstack(encode(lib,rows))),Cost())
        test=data[task+'test']
        correct=int(np.sum(predict(test)==target(task,test)))
        hits=int(np.sum(predict(data['aux'])==target(task,data['aux'])))
        print(s,t,correct,hits,flush=True)
        yield dict(seed=s,source=t,test_correct=correct,n=len(test),train_correct=hits,
            train_n=len(y),fit_macs=c.train_macs,fit_seconds=c.seconds)
    np.savez(DIR/f'dense-{s}.npz',**par)

if __name__=='__main__':
    writecsv('dense.csv',[r for s in SEEDS for r in run(s)])
