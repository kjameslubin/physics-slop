from evidence import *
TRAIN_SEEDS=(120471,283532,474884,762045,959603,374207)
def train_one(job):
    seed,flip=job
    with tempfile.TemporaryDirectory() as tmp:
        rows,ds=fixtures(Path(tmp),seed,flip,'train')
        records=[]
        for name,k in zip(TRAIN,targets(seed)):
            y=[teacher(row,k,name) for row in rows]
            store={}
            def pilot(obs,ys):
                store['bank'],store['ops']=bank(obs,ys,generate(ys[0][0]))
                return old(obs,ys,'position')
            run=grade(race(ds,y[:6],flip,pilot),ds,y)
            records.append(dict(seed=seed,flip=flip,task=name,kind=y[0][0],run=run,**store))
        return records
def learn(data,kind):
    # Supervision is the lane of a verified fit. A failed search gives no label.
    examples=[r for r in data if r['kind']==kind and r['run']['ok']]
    rules=generate(kind)
    def loss(selection):
        rankcost=0.
        for v in examples:
            target=v['run']['winner']
            scores=combine(v['bank'],[string(r) for r in selection])
            rankcost+=sum((1 if z>scores[target] else .5 if z==scores[target] else 0)
                         for j,z in enumerate(scores) if j!=target)
        return rankcost+.015*sum(1+len(a)+len(b) for a,b in selection)
    chosen=[];log=[]
    for step in range(4):
        best=min((r for r in rules if r not in chosen),key=lambda r:loss(chosen+[r]),default=None)
        if best is None or loss(chosen+[best])>=loss(chosen):break
        chosen.append(best)
        log.append([string(best),loss(chosen)])
    if not chosen:raise ValueError((kind,len(examples)))
    print(kind,len(examples),len(rules),log,flush=True)
    return chosen
if __name__=='__main__':
    f.seal()
    t=perf_counter()
    with ProcessPoolExecutor(max_workers=4) as pool:
        rows=sum(pool.map(train_one,[(s,bool(i%2)) for i,s in enumerate(TRAIN_SEEDS)]),[])
    print(Counter((v['task'],v['run']['ok']) for v in rows))
    save('train.json',rows)
    model={k:learn(rows,k) for k in ('S','SS','I')}
    save('model.json',dict(rules=model,wall_s=perf_counter()-t,proposals=sum(r['run']['attempts'] for r in rows),
             comparisons_and_transforms=sum(v['ops'] for v in rows),inner=sum(v['run']['costs']['inner'] for v in rows)))
