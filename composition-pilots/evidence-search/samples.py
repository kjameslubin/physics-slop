"""Reconstruct changed answers on fresh draws using only the logged seeds."""
from fresh import *
def inspect(v):
    idx=2*f.TEST.index(v['task'])+int(v['scope']=='config')
    rng=random.Random(random.Random(v['seed']*100+idx).randrange(10**9)+3145)
    log=v['q']
    with tempfile.TemporaryDirectory() as tmp:
        cases=[tree(Path(tmp)/str(j),rng,v['flip']) for j in range(12)]
        progs=[vm.compile_words(PAIR,words) for words in log['candidates']]
        outputs=[[vm.visible(vm.execute(q[0],p),False) for p in progs] for q in cases]
        assert [len(progs)**2-sum(n*n for n in Counter(row).values()) for row in outputs]==log['split']
        q=cases[log['choice']]
        truth=f.reference(q,v['scope'],v['task'])
        pred=outputs[log['choice']]
        assert truth==pred[v['active']] and truth!=pred[0]
        return dict(task=v['task'],scope=v['scope'],seed=v['seed'],flip=v['flip'],args=q[0].args,
                files=sorted(str(x.relative_to(q[0].root)) for x in q[0].root.rglob('*') if x.is_file()),
                initial=log['candidates'][0],first=pred[0],selected=log['candidates'][v['active']],answer=truth,
                unique_outputs=len(set(pred)),rivals=len(progs)-1)
if __name__=='__main__':
    freeze()
    examples=[inspect(v) for v in read('fresh.json') if not v['correct']]
    save('examples.json',examples)
    for k in ('last_file','lower_last'):print(next(x for x in examples if x['task']==k))
