from evaluate import *
SEEDS=(729379,854207)
def freeze():
    inputs=['common.py','learn.py','beam.py','tasks.py','evaluate.py','final_run.py','protocol.md',
            'policy.npz','practice.json','selection.json','training.json']
    hashes={p:hashlib.sha256((HERE/p).read_bytes()).hexdigest() for p in inputs}
    for p in ['language.py','worlds.py','guide.py','solve.py','trial.py','transfer.py','lessons.json','transfer.json',
              'trial-82507-0.json','trial-82507-1.json','defined.npz']:
        hashes['../functional-os/'+p]=vm.sha(p)
    if not (HERE/'lock.json').exists():save('lock.json',hashes)
    assert hashes==load('lock.json')
def launch():
    check()
    freeze()
    keep=tuple(load('selection.json')['keep'])
    pair=GROUPS[0]
    arms={'base':('both',()),'pair':('both',pair),'chosen':('both',keep),'all':('both',ALL),
          'recent':('recent',pair),'rule':('progress',keep)}
    with ProcessPoolExecutor(max_workers=4) as pool:
        for split in ('new','known'):
            if split=='known':
                arms.update(old=('old',pair),guide=('guide',pair),rule_pair=('progress',pair))
            for seed in SEEDS:
                file=f'{split}-{seed}.json'
                if (HERE/file).exists():continue
                # Split long runs across arms to distribute the heavier tree cases.
                subsets=[dict(list(arms.items())[i:i+2]) for i in range(0,len(arms),2)]
                jobs=[(split,seed,f,k,subset) for subset in subsets for f in (False,True)
                      for k in (['tree','notes'] if split=='known' else ['tree','notes','local','file'])]
                result={}
                t=perf_counter()
                for part in pool.map(run,jobs):
                    for v in part:
                        key=(v['name'],v['flip'])
                        if key not in result:result[key]=v
                        else:
                            assert result[key]['labels']==v['labels']
                            result[key]['runs'].update(v['runs'])
                rr=list(result.values())
                assert all(set(v['runs'])==set(arms) for v in rr)
                save(file,dict(arms=arms,rows=rr,wall_s=perf_counter()-t))
                print(file,round(perf_counter()-t),[(k,totals(rr,k)['first'],totals(rr,k)['charge'],sum(v['runs'][k]['success'] for v in rr)) for k in arms],flush=True)
    freeze();check()
if __name__=='__main__':launch()
