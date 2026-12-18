from edits import *
def prediction_bank(folder,d,ps,seed,flip,memory=None):
    plans={'old':old_bank(folder/'old',ps,seed,flip),'fixed':fixed(folder/'fixed',ps,flip)}
    for mode in ('active','random','syntax')+(('memory',) if memory else ()):
        nd,pred,info=plan(folder/mode,d,ps,seed,mode,memory)
        plans[mode]=project_row(nd),pred,info
    return plans
def evaluation(plans,ps,checks,scope,target,tasks):
    # Freeze all candidate trees before consulting the referee.
    chosen={}
    for method,(world,pred,info) in plans.items():
        answers={task:target(world,scope,task) for task in tasks}
        choices={task:select(pred,g) for task,g in answers.items()}
        chosen[method]=dict(info=info,answers=answers,choices=choices,pred=pred,separates=len(set(answers.values())))
    chosen['initial']=dict(choices={task:0 for task in tasks})
    truth={k:[target(row,scope,k) for row in checks] for k in tasks}
    assert len(set(map(tuple,truth.values())))==len(tasks)
    signatures=[[predict(v[0],p) for v in checks] for p in ps]
    valid={k:[i for i,m in enumerate(signatures) if m==truth[k]] for k in tasks}
    for r in chosen.values():
        r['passed']=[k for k,j in r['choices'].items() if j in valid[k]]
    return valid,chosen
def summarize(rows):
    out={}
    for method in rows[0]['arms']:
        rr=[r['arms'][method] for r in rows]
        out[method]=dict(passed=sum(len(r['passed']) for r in rr),n=sum(len(r['choices']) for r in rr),
            full=sum(len(r['passed'])==len(r['choices']) for r in rr),
            by_task=Counter(k for r in rr for k in r['passed']),
            separable=sum(r.get('separates',0) for r in rr),inner=sum(r.get('info',{}).get('cost',{}).get('inner',0) for r in rr),
            ms=round(sum(r.get('info',{}).get('ms',0) for r in rr),2))
    return out
def report(path,rows):
    tot=summarize(rows)
    dump(path,dict(totals=tot,rows=rows))
    print(path,'coverage',sum(bool(z) for r in rows for z in r['valid'].values()))
    print([(k,v['passed'],v['separable'],v['full']) for k,v in tot.items()],flush=True)
