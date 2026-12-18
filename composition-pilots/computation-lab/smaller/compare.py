"""Measure independent searches against the same SQLite oracle. No refitting here."""
from search import ROOT, batch, Teacher
from basis import Machine
from machine import Executable
import random, time, statistics, gc, json, itertools,hashlib

def load(f):return json.loads(f.read_text())
def stamp(f):return hashlib.sha256(f.read_bytes()).hexdigest()

def lookups(program,width):
    col=0;from_row=False;keys=set()
    for op in program:
        if op=='next':col=(col+1)%width
        elif op.startswith('step'):
            if not from_row:keys.add(col if op=='step' else int(op[-1]))
            from_row=not from_row
    return sorted(keys)

def make(rows,program,indexed):
    m=Machine(rows,indexed=indexed)
    return lambda q:m.run(program,q)

def measure(factory,qs,answer):
    t=time.perf_counter()
    run=factory()
    m=time.perf_counter()
    got=[run(q) for q in qs]
    u=time.perf_counter()
    assert got==answer
    return dict(setup_ms=(m-t)*1000,query_ms=(u-m)*1000,total_ms=(u-t)*1000)

def med(recs):
    return {k:statistics.median(d[k] for d in recs) for k in recs[0]}

def tune(program,rows,qs):
    keys=lookups(program,len(rows[0]))
    run=make(rows,program,keys)
    answer=[run(q) for q in qs]
    trials=[]
    for bits in itertools.product([0,1],repeat=len(keys)):
        subset=[k for k,on in zip(keys,bits) if on]
        trials.append(dict(indexed=subset,**med([measure(lambda: make(rows,program,subset),qs,answer) for _ in range(3)])))
    return dict(picked=min(trials,key=lambda d:d['total_ms'])['indexed'],trials=trials)

if __name__=='__main__':
    paths={'old':ROOT.parent/'frozen.json','sum':ROOT/'sum.json','cursor':ROOT/'cursor.json'}
    spec={m:load(p) for m,p in paths.items()}
    fit,qs=batch('fit',721)
    truth=Teacher(fit)
    trace={}
    for name in ('sum','cursor'):
        record=spec[name]
        m=Machine(fit)
        assert record['program'] is not None
        assert all(m.run(record['program'],q)==truth.run(q) for q in qs)
        trace[name]=[]
        assert m.run(record['program'],541,trace[name])==truth.run(541)
    tuning,q2=batch('tune',722)
    settings={m:tune(spec[m]['program'],tuning,q2[:128]) for m in ('sum','cursor')}
    print('indexed',[(m,d['picked']) for m,d in settings.items()],flush=True)
    report=dict(hashes={m:stamp(p) for m,p in paths.items()},trace541=trace,tuning=settings)
    test,pool=batch('test',723)
    sample=pool[:512]
    ref=Teacher(test)
    factories={'old':lambda:Executable(test,spec['old']['program'],spec['old']['cache']).run}
    for name,setting in settings.items():
        factories[name]=lambda name=name:make(test,spec[name]['program'],settings[name]['picked'])
    runners={m:create() for m,create in factories.items()}
    answers=[];scores={m:0 for m in spec}
    short=0;errors=[]
    for i,q in enumerate(pool):
        expected=ref.run(q)
        short+=len(expected)<5
        if i<len(sample):answers.append(expected)
        for m,run in runners.items():
            output=run(q)
            scores[m]+=output==expected
            if output!=expected and len(errors)<12:
                errors.append(dict(model=m,q=q,predicted=output,expected=expected))
    print('test',scores,len(pool),short,flush=True)
    report.update(exact=scores,queries=len(pool),short=short,errors=errors)
    raw={m:[] for m in spec}
    for s in range(5):
        order=list(spec)
        random.Random(724+s).shuffle(order)
        for m in order:
            gc.collect()
            raw[m].append(measure(factories[m],sample,answers))
    report.update(benchmark_queries=len(sample),wall=raw,medians={m:med(v) for m,v in raw.items()})
    print(report['medians'],flush=True)
    (ROOT/'comparison.json').write_text(json.dumps(report,indent=2)+'\n')
