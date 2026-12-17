"""Fit all controllers and dense models. Evaluation is a separate command."""
import json,sys
from time import perf_counter
from learner import DIR, Library, Cost, name, discover, fit_dense, fallback, np
from tasks import BUDGETS, draw, encode, target, SEEDS
BASE=DIR.parent/'fork-pilot'

def save_result(r):
    return {**r,'cost':r['cost'].fields(),'text':name(r['program'])}

def learn(seed):
    rows=draw(seed)
    w=dict(np.load(BASE/f'weights-{seed}.npz'))
    base=Library(w)
    found={}
    points=[]
    params={}
    def record(t,m,arm,r,macro=()):
        points.append(dict(task=t,m=m,arm=arm,macro=macro,**save_result(r)))
    def store(k,p):
        params.update({f'{k}_{j}':a for j,a in enumerate(p)})
    for i,t in enumerate('EFG'):
        x=encode(base,rows[t])
        y=target(t,rows[t])
        raw=discover(base,x,y,BUDGETS,3 if t=='E' else 7)
        found[t]=raw
        for m in BUDGETS:
            record(t,m,'raw',raw[m])
            dense,cost=fit_dense([a[:m] for a in x],base.z[y[:m]],seed*100000+10000*i+m)
            store(f'{t}{m}',dense)
            points.append(dict(task=t,m=m,arm='flat',cost=cost.fields()))
        print(seed,t,'raw',name(raw[64]['program']),raw[64]['train_hits'],
              round(raw[64]['cost'].fields()['macs']/1e9,4),flush=True)
        if t=='E':
            continue
        if t=='F':
            reps=discover(base,x,y,BUDGETS,7,'repeat')
            for m,r in reps.items():
                record(t,m,'repeat_first',r)
                record(t,m,'repeat',fallback(r,raw[m]))
        groups={}
        for m,r in found['E'].items():
            if r['passed']:
                groups.setdefault(r['program'],[]).append(m)
            else:
                record(t,m,'nested',dict(raw[m],fallback=True,no_promotion=True))
        for macro,ms in groups.items():
            lib=Library(w,macro)
            promoted=discover(lib,x,y,ms,3,'promote')
            for m,r in promoted.items():
                record(t,m,'nested_first',r,macro)
                record(t,m,'nested',fallback(r,raw[m]),macro)
                if m==64:
                    print(seed,t,'nested',name(r['program']),r['train_hits'],flush=True)
    e=found['E'][64]
    if e['passed']:
        teacher=Library(w,e['program'])
        examples=encode(teacher,rows['aux'])
        bill=Cost()
        tic=perf_counter()
        h=teacher.run(e['program'],examples,bill)
        bill.seconds=perf_counter()-tic
        student,fit=fit_dense(examples,h,seed*10000+132,True)
        store('student',student)
        points.append(dict(task='E',m=64,arm='student',cost=(bill+fit).fields()))
        lib=Library(w,e['program'],student)
        r=discover(lib,encode(lib,rows['F']),target('F',rows['F']),[64],3,'promote')[64]
        record('F',64,'student_first',r,e['program'])
        record('F',64,'student_search',fallback(r,found['F'][64]),e['program'])
        ref=next(p for p in points if p['task']=='F' and p['arm']=='nested' and p['m']==64)
        points.append(dict(task='F',m=64,arm='substitute',macro=e['program'],
                           program=ref['program'],text=ref['text'],cost=Cost().fields()))
    np.savez(DIR/f'models-{seed}.npz',**params)
    (DIR/f'choices-{seed}.json').write_text(json.dumps(points,indent=1)+'\n')

if __name__=='__main__':
    for seed in (map(int,sys.argv[1:]) if len(sys.argv)>1 else SEEDS):
        learn(seed)
