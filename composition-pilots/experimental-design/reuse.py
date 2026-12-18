"""Leave one seed and all its scopes and argument orders out of script selection."""
from protocol_api import *
def responses(job):
    dataset,i,candidates=job
    v=read(dataset+'.json')['rows'][i]
    s=v['scope'];seed=v['seed'];flip=v['flip']
    family='scalar' if dataset=='scalar-follow' else dataset
    codes=v['programs'] if family=='scalar' else v['search']['programs']
    ps=[vm.compile_words(PAIR,words) for words in codes]
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        d=fixture(root/'demo',seed,0,flip,family)[0]
        where=focus(d,ps)
        preds=[];labels=[];usage=[]
        for code in candidates:
            nd=mutate(root/str(len(preds)),d,where,code)
            preds.append(tuple(predict(nd,p) for p in ps))
            usage.append(cost([nd]))
            # For counterfactual grading only. Selection uses predictions alone.
            labels.append({k:target(project_row(nd),s,k) for k in TASKS[family]})
    return dict(preds=preds,labels=labels,costs=usage)
def run(dataset,pool):
    rows=read(dataset+'.json')['rows']
    candidates=[x['arms']['active']['info']['actions'] for x in rows]
    matrix=list(pool.map(responses,[(dataset,j,candidates) for j in range(len(rows))]))
    records=[]
    for seed in protocol.DRAWS:
        train=[i for i,v in enumerate(rows) if v['seed']!=seed]
        points=[0]*len(train)
        for i in train:
            scores,n=score([matrix[i]['preds'][j] for j in train],True)
            points=[v+w for v,w in zip(points,scores)]
        top=max(range(len(train)),key=lambda j:(points[j],-len(candidates[train[j]])))
        index=train[top]
        assert rows[index]['seed']!=seed
        for i,v in enumerate(rows):
            if v['seed']!=seed:continue
            def outcome(j):
                answers=matrix[i]['labels'][j]
                pred=matrix[i]['preds'][j]
                return [k for k,valid in v['valid'].items() if select(pred,answers[k]) in valid]
            records.append(dict(row=i,excluded=seed,source=index,script=candidates[index],
                    points=points,passed=outcome(index),
                    uniform=sum(len(outcome(j)) for j in train)/len(train),cost=matrix[i]['costs'][index]))
    print(dataset,sum(len(x['passed']) for x in records),sum(x['uniform'] for x in records),
          sum(x['cost']['inner'] for x in records),flush=True)
    dump(dataset+'-reuse.json',records)
if __name__=='__main__':
    seal()
    with ProcessPoolExecutor(max_workers=4) as pool:
        for dataset in ('lists','counts','scalar-follow'):run(dataset,pool)
