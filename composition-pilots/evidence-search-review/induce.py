"""Keep the original greedy loss. Let comparisons return lists as well as scalars."""
from balanced import *
import fit,itertools
SCALAR=e.generate('SS')
def list_programs():
    checks=[(),('a','c','a','b'),('z','t','z'),('m','b','a','m','b')]
    seen=set();codes=[]
    for n in range(3):
        for body in itertools.product(('sort','reverse','unique'),repeat=n):
            sig=tuple(e.calc(x,body) for x in checks)
            if sig not in seen:seen.add(sig);codes.append(body)
    return codes
SEQ=sorted(itertools.product(list_programs(),repeat=2),key=lambda z:(len(z[0])+len(z[1]),z))
RICH=SCALAR+SEQ
def train(job):
    seed,flip,balanced=job
    with tempfile.TemporaryDirectory() as tmp:
        rows,ds=e.fixtures(Path(tmp),seed,flip,'train')
        if balanced:
            rng=random.Random(seed+19281)
            for x in rows[:8]:balance(x,rng)
        records=[]
        for name,idx in zip(e.TRAIN,e.targets(seed)):
            ys=[e.teacher(x,idx,name) for x in rows]
            if ys[0][0]!='SS':continue
            bank={}
            def pilot(obs,y):
                bank['table'],bank['cost']=e.bank(obs,y,RICH)
                return e.old(obs,y,'position')
            trial=e.grade(e.race(ds,ys[:6],flip,pilot),ds,ys)
            for k in ['ms','score_ms']:trial.pop(k)
            records.append(dict(seed=seed,task=name,kind='SS',run=trial,bank=bank['table'],features=bank['cost']))
    return records
def choose(records,pool):
    old=fit.generate
    try:
        fit.generate=lambda k:pool
        # The selector sees only the winning index of a verified race and rule scores.
        return fit.learn(records,'SS')
    finally:fit.generate=old
def main():
    out={};models={}
    with ProcessPoolExecutor(max_workers=3) as pool:
        for kind in ('normal','balanced'):
            records=sum(pool.map(train,[(s,bool(i%2),kind=='balanced') for i,s in enumerate(fit.TRAIN_SEEDS)]),[])
            if kind=='normal':
                orig={(x['seed'],x['task']):x for x in e.read('train.json')}
                for x in records:
                    old=orig[x['seed'],x['task']]
                    for k in ('code','winner','attempts','ok'):assert x['run'][k]==old['run'][k]
                    assert all(x['bank'][k]==v for k,v in old['bank'].items())
            for name,grammar in [('scalar',SCALAR),('lists',RICH)]:
                models[kind+'_'+name]=choose(records,grammar)
            out[kind]=dict(success=sum(v['run']['ok'] for v in records),attempts=sum(v['run']['attempts'] for v in records),
                    inner=sum(v['run']['costs']['inner'] for v in records),features=sum(v['features'] for v in records),records=records)
    save('training',dict(data=out,models=models,scalar=len(SCALAR),lists=len(SEQ)))
    assert [e.string(v) for v in models['normal_scalar']]==[e.string(v) for v in e.read('model.json')['rules']['SS']]
    print('models',models)
if __name__=='__main__':main()
