"""Train, freeze, and compare execution methods on the same unseen fixtures."""
from collections import Counter,defaultdict
from pathlib import Path
from time import perf_counter
from statistics import median
import argparse
import hashlib
import json
import platform
import random
import numpy as np
from episodes import episode, MODULES, references
from machine import Shell, VM, OPS
from training import demonstrations
from vocabulary import SEEDS, SLOTS, X, init, learn_table, mine, train, branch, choose, invoke

ARMS=('primitive','straight','loop','cached','cached_loop','lookup')
def dump(p,record):
    p.write_text(json.dumps(record,indent=2,sort_keys=True)+'\n')

def learn(out):
    start=perf_counter()
    traces,meta=demonstrations()
    teacher_seconds=perf_counter()-start
    table=learn_table(traces)
    start=perf_counter()
    tokens=mine(traces)
    mine_ms=1000*(perf_counter()-start)
    frozen={}
    stats={}
    for seed in SEEDS:
        p=init(seed)
        common=train(p,table,[],100)
        report={'common':common}
        for name,t in [('primitive',[]),('expanded',tokens)]:
            model,err=branch(p,t)
            report[name]=train(model,table,t,140)
            report[name]['max_split_error']=err
            frozen[seed,name]=model
        assert report['expanded']['training_macs']==report['primitive']['training_macs']
        stats[seed]=report
    weights={f'{s}_{n}_{i}':a for (s,n),model in frozen.items() for i,a in enumerate(model)}
    np.savez(out/'weights.npz',**weights)
    record=dict(tokens=tokens,meta=meta,teacher_seconds=teacher_seconds,mining_ms=mine_ms,
                tasks=len(traces),decisions=sum(len(t) for _,t in traces),stats=stats,
                table=[[g,e,a] for (g,e),a in table.items()],slots=SLOTS,
                parameters=sum(a.size for a in p),digest=hashlib.sha256((out/'weights.npz').read_bytes()).hexdigest())
    dump(out/'library.json',record)
    return record

def load(out):
    info=json.loads((out/'library.json').read_text())
    assert info['digest']==hashlib.sha256((out/'weights.npz').read_bytes()).hexdigest()
    with np.load(out/'weights.npz',allow_pickle=False) as weights:
        models={(s,n):[weights[f'{s}_{n}_{i}'] for i in range(4)] for s in SEEDS for n in ('primitive','expanded')}
    return info,models

def session(root,commands,expected,arm,model,tokens,table,cache):
    sh=Shell(root,root,root)
    use=arm in ('loop','straight','cached_loop')
    count=len(OPS)+(len(tokens) if use else 0)
    rows=[]
    for i,q in enumerate(commands):
        m=VM(sh,q)
        decisions=dispatch=calls=0
        error=None
        clock=perf_counter()
        try:
            while m.code is None:
                k=(q.goal,m.event)
                dispatch+=1
                if arm=='lookup':
                    act=table[k]
                elif arm.startswith('cached') and k in cache:
                    act=cache[k]
                else:
                    act=choose(model,*k,count)
                    decisions+=1
                    if arm.startswith('cached'):cache[k]=act
                if act<len(OPS):m.step(OPS[act])
                else:
                    calls+=1
                    invoke(m,tokens[act-len(OPS)],arm=='straight')
        except (IndexError,KeyError,RuntimeError,AttributeError,OSError) as ex:
            error=type(ex).__name__
        finally:
            m.cleanup()
        elapsed=(perf_counter()-clock)*1000
        result=m.result()
        rows.append(dict(i=i,goal=q.goal,exact=int(result==expected[i]),status=expected[i].status,
                         decisions=decisions,dispatch=dispatch,calls=calls,vm=m.ticks,
                         observations=m.obs,reads=m.reads,bytes=m.bytes_seen,ms=elapsed,error=error,
                         digest=hashlib.sha256(repr(result).encode()).hexdigest()[:16]))
    return rows

KEYS=('exact','decisions','dispatch','calls','vm','observations','reads','bytes','ms')
def summed(rows):
    return {key:sum(row[key] for row in rows) for key in KEYS}

def evaluate(out,split):
    info,models=load(out)
    table={(g,e):OPS.index(a) for g,e,a in info['table']}
    tokens=info['tokens']
    records=defaultdict(list)
    caches=defaultdict(dict)
    meta=[]
    examples={}
    for i in range(len(MODULES[split])):
        with episode(split,i) as (root,commands,ident):
            meta.append(ident)
            expected=references(root,commands)
            for seed in SEEDS:
                arms=list(ARMS)
                random.Random(seed*1000+i).shuffle(arms)
                for arm in arms:
                    name='expanded' if arm in ('loop','straight','cached_loop') else 'primitive'
                    rows=session(root,commands,expected,arm,models[seed,name],tokens,table,caches[seed,arm])
                    records[seed,arm].extend(rows)
                    if seed==SEEDS[0] and i==0:
                        examples[arm]=rows
    assert not ({m['sha256'] for m in meta}&{m['sha256'] for m in info['meta']})
    full={a:[summed(records[s,a]) for s in SEEDS] for a in ARMS}
    report={a:{k:median(row[k] for row in full[a]) for k in KEYS} for a in ARMS}
    total=len(records[SEEDS[0],'primitive'])
    summaries={}
    for a in ARMS:
        rows=records[SEEDS[0],a]
        summaries[a]={g:summed([r for r in rows if r['goal']==g]) for g in sorted({r['goal'] for r in rows})}
    mismatch={}
    for s in SEEDS:
        raw=records[s,'primitive']
        for a in ARMS:
            mismatch[f'{s}-{a}']=sum(any(u[k]!=v[k] for k in ['vm','reads','observations','bytes','digest'])
                                        for u,v in zip(raw,records[s,a],strict=True))
    result=dict(split=split,system=platform.system(),python=platform.python_version(),numpy=np.__version__,
                total=total,meta=meta,errors_expected=sum(r['status']!=0 for r in records[SEEDS[0],'primitive']),
                per_seed=full,median=report,by_goal_seed14=summaries,examples=examples,
                mismatches_vs_primitive=mismatch)
    dump(out/(split+'.json'),result)
    print(split,total,'max disagreements',max(mismatch.values()))
    for a in ARMS:
        print(a, {k:round(v,2) for k,v in report[a].items() if k!='bytes'},flush=True)
    print('exact by seed',[[r['exact'] for r in full[a]] for a in ARMS])

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('action',choices=['fit','dev','test','all'])
    parser.add_argument('--out',type=Path,default=Path('results'))
    args=parser.parse_args()
    args.out.mkdir(parents=True,exist_ok=True)
    if args.action in ('fit','all'):
        info=learn(args.out)
        print(info['tasks'],'training commands',len(info['table']),'states',len(info['tokens']),'tokens',info['parameters'],'parameters')
    for part in ('dev','test'):
        if args.action in (part,'all'):evaluate(args.out,part)
