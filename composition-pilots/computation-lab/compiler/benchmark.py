"""Measure application of the frozen plan. Never choose a plan from these scores."""
from optimize import *
import gc,math,hashlib

def frozen_lib(w,log):
    plans_all=[p for d in log['survivors'] for p in plans(Walk(tuple(d['cols']),d['save'],d['mask'],d['negative'],d['k']))]
    win=transfer(w,log['rule'])
    assert win.name()==log['winner'] and win in plans_all
    return Library(plans_all),win

def validate(lib,p,code,data):
    for table,qs in data:
        orig=Machine(table,indexed=tuple(set(p.walk.cols[::2])))
        ref=[orig.run(code,q) for q in qs]
        assert verify(lib,[p],table,qs,ref)==[p]

def compile_fixed(code,data,mode,rule=None):
    t=clock()
    w=lower(code,len(data[0][0][0]))
    if mode=='direct':p=Plan(w)
    elif mode=='static':p=Plan(w,(),'select_k')
    elif mode=='reuse':p=transfer(w,rule)
    else:raise ValueError(mode)
    lib=Library([p])
    tc=clock()
    validate(lib,p,code,data)
    end=clock()
    return lib,p,dict(cost_ms=end-t,compile_ms=tc-t,check_ms=end-tc,plan=p.name())

class Interpreter:
    def __init__(self,table,code):
        self.m=Machine(table,indexed=tuple(sorted(set(lower(code,len(table[0])).cols[::2]))))
        self.code=code
    def run(self,q):return self.m.run(self.code,q)
    def close(self):pass

def med(trials):
    return {name:median(r[name] for r in trials) for name in trials[0]}

def run_bench(code,compiled,table,qs,oracle,repeats=5):
    factories={'python':lambda:Interpreter(table,code),'sqlite':lambda:oracle(table)}
    for tag,(lib,p,_) in compiled.items():
        factories[tag]=lambda lib=lib,p=p:Handle(lib,p,table)
    ref=oracle(table)
    truth=[ref.run(q) for q in qs]
    ref.db.close()
    records={m:[] for m in factories}
    exact={};sample=512
    for rep in range(repeats):
        names=list(factories);random.Random(835+rep).shuffle(names)
        for tag in names:
            gc.collect()
            t=clock()
            obj=factories[tag]()
            setup=clock()-t
            if tag=='sqlite':setup=obj.ms_index
            run=obj.run
            a0=qs[:sample];a1=qs[sample:]
            t1=clock()
            first=[run(q) for q in a0]
            t2=clock()
            rest=[run(q) for q in a1]
            t3=clock()
            if tag=='sqlite':obj.db.close()
            else:obj.close()
            del run,obj
            got=first+rest
            exact[tag]=sum(x==y for x,y in zip(got,truth,strict=True))
            assert got==truth,(rep,tag,exact[tag])
            records[tag].append(dict(setup_ms=setup,first512_ms=t2-t1,total512_ms=setup+t2-t1,
                                    sweep_ms=t3-t1,total_ms=setup+t3-t1))
        print('pass',rep+1,'complete',flush=True)
    timings={name:med(r) for name,r in records.items()}
    cost={name:0.0 for name in factories}
    for name,(_,_,info) in compiled.items():cost[name]=info['cost_ms']
    model={}
    for name,r in timings.items():
        once=cost[name]+r['setup_ms']
        rate=r['sweep_ms']/len(qs)
        model[name]=dict(prepare_ms=cost[name],once_ms=once,per_query_us=1000*rate,
                         cold512_ms=cost[name]+r['total512_ms'],cold_sweep_ms=cost[name]+r['total_ms'],
                         projected_ms={str(n):once+n*rate for n in (1,512,len(qs),100000,1000000)})
    cross={}
    for target in model:
        cross[target]={}
        for old in model:
            dt=(model[old]['per_query_us']-model[target]['per_query_us'])/1000
            start=model[target]['once_ms']-model[old]['once_ms']
            if dt>0:cross[target][old]=max(0,math.floor(start/dt)+1)
    return dict(queries=len(qs),nonempty=sum(bool(t) for t in truth),scores=exact,measurements=records,
                medians=timings,amortized=model,crossover=cross,cold={m:v[2] for m,v in compiled.items()})

def main():
    log=read(ROOT/'frozen.json');code=cursor()
    assert code==log['input']
    train=[batch('fit',721),batch('tune',722)]
    w=lower(code,4)
    tuned,plan=frozen_lib(w,log)
    compiled={m:compile_fixed(code,train,m) for m in ('direct','static')}
    compiled['tuned']=(tuned,plan,dict(cost_ms=log['cost_ms'],**log['phases_ms'],plan=log['winner']))
    assert log['restricted']==compiled['static'][1].name()
    table,qs=batch('test',723)
    result=run_bench(code,compiled,table,qs,Teacher)
    result['frozen_sha256']=hashlib.sha256((ROOT/'frozen.json').read_bytes()).hexdigest()
    result['original_discovery_ms']=read(ROOT.parent/'smaller'/'cursor.json')['fit_ms']
    print(result['scores'],result['medians'],result['crossover'],result['cold'])
    dump('benchmark.json',result)
if __name__=='__main__':main()
