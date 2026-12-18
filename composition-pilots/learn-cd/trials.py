from learner import *
from world import tutorial,names,sample,teacher,path_training,model_digest,ROOT
from collections import Counter,defaultdict
from statistics import median
from time import perf_counter_ns
import hashlib

SEEDS=100
TREES=48
BUDGETS=(1,2,4,8,16,27)
def timer():return perf_counter_ns()/1e6
def write(name,obj):(ROOT/name).write_text(json.dumps(obj,indent=2,ensure_ascii=True)+'\n')
def observed_data(extra):
    with tutorial(extra) as (root,g):
        tests=names()+(['pipe-in','first\nsecond'] if extra else [])
        pool=[(g.start.here+(arg,),teacher(root,g,[arg])[0].ok) for arg in tests]
        cmds=path_training();out=teacher(root,g,cmds)
        path=list(zip([g.start]+[z.state for z in out[:-1]],cmds,out))
    return g,pool,path

def train(extra=False, methods=ARMS, rank=ordered, prefix=""):
    g,pool,path=observed_data(extra)
    lib=libraries(g)
    logs=[];curves=defaultdict(Counter);policies={};selections=Counter()
    for seed in range(SEEDS):
        common=pool[:27];random.Random(seed).shuffle(common)
        examples=common+pool[27:]
        arms=list(methods);random.Random(200+seed).shuffle(arms)
        for arm in arms:
            t0=timer()
            order=rank(arm,lib,seed)
            obs=Observer(g)
            t1=timer()
            trace,stats=learn_guard(examples,order,obs)
            t2=timer()
            guard=trace[-1][0]
            policy,counts=learn_policy(g,guard,path)
            t3=timer()
            old=policies.setdefault(guard,policy)
            assert old==policy
            selections[arm,guard]+=1
            for n in BUDGETS:curves[arm,n][trace[n-1][0]]+=1
            stable=1+max([0]+[j+1 for j,(p,_) in enumerate(trace) if p!=guard])
            logs.append(dict(seed=seed,arm=arm,guard=guard,stable=stable,
                             ordered_ms=t1-t0,guard_ms=t2-t1,policy_ms=t3-t2,total_ms=t3-t0,
                             policy_trials=sum(counts.values()),**stats))
    policy=next(iter(policies.values()))
    assert all(x==policy for x in policies.values())
    summary={}
    for arm in methods:
        group=[d for d in logs if d['arm']==arm]
        summary[arm]={k:median(d[k] for d in group) for k in ('stable','candidates','checks','policy_trials','guard_ms','total_ms','listings')}
        summary[arm]['winners']=[dict(n=n,guard=guard) for (a,guard),n in selections.items() if a==arm]
    result=dict(sha256=model_digest(),extra=extra,predicate_pool=len(lib[0]),policy=policy,summary=summary,logs=logs,
                curves={arm:{n:[dict(guard=g,count=c) for g,c in curves[arm,n].items()] for n in BUDGETS} for arm in methods})
    print('extra',extra,'policy',policy,flush=True)
    for arm,d in summary.items():print(arm,d,flush=True)
    write(prefix+('supplement.json' if extra else 'frozen.json'),result)
    return result

def load(name):return json.loads((ROOT/name).read_text())

def collect():
    boards=[]
    for seed in range(TREES):
        context,sessions=sample(seed)
        with context as (root,g):
            seqs=[(group,cmds,teacher(root,g,cmds)) for group,cmds in sessions]
            # Reset after each name for the separate one-step learning curve.
            keys=[k[-1] for k in g.info if k[:-1]==g.start.here and k]+['none','missing','line','break']
            reset='/'+g.start.here[0]
            steps=teacher(root,g,[arg for key in keys for arg in (key,reset)])
            points=[(g.start.here+(name,),r.ok) for name,r in zip(keys,steps[::2])]
            boards.append((g,seqs,points))
        if seed%12==11:print('collected',seed+1,flush=True)
    return boards

def replay(board,guard,policy,cache=True,examples=False):
    g,seqs,pts=board
    obs=Observer(g,cache)
    counts=Counter();wrong=[]
    for group,cmds,truth in seqs:
        state=g.start
        hits=0
        for cmd,ref in zip(cmds,truth,strict=True):
            predicted=run(g,obs,guard,policy,state,cmd)
            if predicted==ref:hits+=1
            elif examples and len(wrong)<4:
                wrong.append(dict(cmd=cmd,group=group,before=state.here,expected=ref.ok,got=predicted.ok,
                                  expected_pwd=ref.state.here,predicted_pwd=predicted.state.here))
            state=predicted.state
        counts[group]+=hits
        counts['exact']+=hits
        counts['sessions']+=int(hits==len(cmds))
    return counts,wrong

def audit(boards, methods=ARMS, prefix=''):
    original=load(prefix+'frozen.json');added=load(prefix+'supplement.json')
    assert original['sha256']==added['sha256']==model_digest()
    assert original['policy']==added['policy']
    policy=original['policy']
    guards={tuple(d['guard']) for rec in [original,added] for d in rec['logs']}
    total=Counter();scores={};bad={}
    for g,seqs,pts in boards:
        for group,cmds,truth in seqs:
            total[group]+=len(cmds);total['exact']+=len(cmds);total['sessions']+=1
    timing={}
    for guard in sorted(guards,key=str):
        hit=Counter();fail=[]
        for board in boards:
            m,miss=replay(board,guard,policy,examples=not fail)
            hit.update(m);fail.extend(miss)
        scores[guard]=hit;bad[guard]=fail
        timing[guard]={}
        for cache in [True,False]:
            times=[]
            for _ in range(5):
                t0=timer()
                for board in boards:replay(board,guard,policy,cache)
                times.append(timer()-t0)
            timing[guard]['cached_ms' if cache else 'uncached_ms']=median(times)
    # Each of the 100 paired trials represents one independently chosen program.
    # Evaluate once per distinct function and weight by the number of trials choosing it.
    def weighted(rec):
        output={}
        for arm in methods:
            rows=[tuple(r['guard']) for r in rec['logs'] if r['arm']==arm]
            report={key:sum(scores[p][key] for p in rows)/len(rows) for key in total}
            report['perfect_runs']=sum(scores[p]['exact']==total['exact'] for p in rows)
            for key in ['cached_ms','uncached_ms']:
                report[key]=median(timing[p][key] for p in rows)
            output[arm]=report
        return output
    point_counts=Counter()
    allcurves={arm:{} for arm in methods}
    allguards={tuple(d['guard']) for a in original['curves'].values() for b in a.values() for d in b}
    acc={g:Counter() for g in allguards}
    for g,seqs,pts in boards:
        obs=Observer(g)
        for node,out in pts:
            category='edge' if ('\n' in node[-1] or node[-1] in ('line','break','channel')) else 'ordinary'
            point_counts[category]+=1;point_counts['all']+=1
            for guard in allguards:
                if obs.test(guard,node)==out:
                    acc[guard][category]+=1;acc[guard]['all']+=1
    for arm in methods:
        for n,choices in original['curves'][arm].items():
            allcurves[arm][n]={key:sum(acc[tuple(d['guard'])][key]*d['count'] for d in choices)/(SEEDS*value)
                                for key,value in point_counts.items()}
    detail=[dict(guard=g,scores=scores[g],errors=bad[g],timing=timing[g]) for g in sorted(guards,key=str)]
    result=dict(total=total,original=weighted(original),extra=weighted(added),by_guard=detail,
                single_names=point_counts,learning_curves=allcurves)
    write(prefix+'scores.json',result)
    print('Totals',total,'single',point_counts)
    for a in methods:
        print(a,{n:round(d['all']*100,2) for n,d in allcurves[a].items()},result['original'][a],result['extra'][a]['exact'])
    for d in detail:print(d['guard'],d['scores']['exact'],d['errors'][:1])

if __name__=='__main__':
    train()
    train(True)
    audit(collect())
