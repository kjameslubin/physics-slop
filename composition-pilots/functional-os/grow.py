"""Exploratory reuse of adjacent calls. No test cases enter the miner."""
from transfer import *
from collections import defaultdict

def mine_pairs():
    sources=defaultdict(set)
    def credit(name,run):
        if not run['success']:return
        calls=run['fits'][run['winner']]['code']
        for a,b in zip(calls,calls[1:]):
            if a.startswith('f') and b.startswith('f') and a[1:].isdigit() and b[1:].isdigit():
                sources[a,b].add(name)
    for f in (0,1):
        credit('project',read(f'trial-82507-{f}.json')['experiments']['ordinary']['runs']['defined'])
    for item in read('transfer.json'):credit(item['task'],item['runs']['defined'])
    return [(list(pair),sorted(tasks)) for pair,tasks in sorted(sources.items()) if len(tasks)>=2]

def extended():
    defs=read('lessons.json')['definitions']
    for pair,tasks in mine_pairs():defs.append(['f'+str(len(defs)),pair])
    return defs

def run():
    seal()
    additions=mine_pairs()
    print('discovered',additions,flush=True)
    defs=extended()
    base=load_policy(True)
    larger=Policy(library(defs),None)
    # Both methods use deterministic unweighted order. The expanded vocabulary
    # has no additional fitted weights. Use only the original six examples.
    results=[]
    for flip in (False,True):
        for txt in (False,True):
            with tempfile.TemporaryDirectory() as tmp:
                samples=fixture(Path(tmp),32113,flip,txt)
                other=Path(tmp)/'new'
                other.mkdir()
                tests=[extra(other/str(i),117239,flip,'test',i,txt) for i in range(24)]
                for task in TASKS:
                    if (task=='lines')!=txt:continue
                    ys=[goal(x,task) for x in samples['ordinary']]
                    ds={k:[row[0] for row in values] for k,values in samples.items()}
                    arms=[]
                    for pp in (base,larger):
                        r=solve(pp,ds['ordinary'],ys,ds['witness'],192,24000,16,12,False)
                        plans=planned(pp,r,ds['query'])
                        arms.append((r,plans))
                    qs=[goal(x,task)[1] for x in samples['query']]
                    truth=[goal(x,task)[1] for x in tests]
                    for r,p in arms:grade(r,p,qs,[d for d,src,ext in tests],truth)
                    a,b=[u[0] for u in arms]
                    results.append(dict(flip=flip,task=task,base=a,expanded=b))
                    print(flip,task,a['success'],b['success'],b['fits'][b['winner']]['code'] if b['success'] else '-',flush=True)
    write('growth.json',dict(additions=additions,rows=results))
if __name__=='__main__':run()
