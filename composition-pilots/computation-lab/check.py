"""Run only the frozen program on the test split. Benchmark on a fixed sample."""
import gc, json, random, statistics, time
from collections import Counter,defaultdict
from hashlib import sha256
from fit import ROOT, batch
from machine import Executable
from reference import Teacher

class Direct:
    """Hand-written control using two maps and a single counting loop."""
    def __init__(self,rows):
        self.where=defaultdict(list);self.co=defaultdict(list)
        for _,r,f,_ in rows:
            self.where[f].append(r)
            self.co[r].append(f)
    def run(self,q):
        counts=Counter()
        for r in self.where.get(q,()):counts.update(self.co[r])
        counts.pop(q,None)
        return tuple(sorted(counts,key=lambda f:(-counts[f],f))[:5])

def test():
    path=ROOT/'frozen.json'
    log=json.loads(path.read_text())
    rows,all_queries=batch('test',723)
    sample=all_queries[:512]
    prog=log['program']
    methods={'scan':lambda:Executable(rows,prog),
             'learned':lambda:Executable(rows,prog,log['cache']),
             'direct':lambda:Direct(rows),'sqlite':lambda:Teacher(rows)}
    controls=Teacher(rows)
    plans=controls.db.execute('EXPLAIN QUERY PLAN '+__import__('reference').SQL,(sample[0],)).fetchall()
    expected=[controls.run(q) for q in sample]
    print('Timing',len(sample),'questions',flush=True)
    trials=defaultdict(list)
    for i in range(5):
        order=list(methods)
        random.Random(724+i).shuffle(order)
        for method in order:
            gc.collect()
            t=time.perf_counter()
            f=methods[method]()
            built=time.perf_counter()
            answers=[f.run(q) for q in sample]
            elapsed=(time.perf_counter()-built)*1000
            init=(built-t)*1000
            if method=='sqlite':
                init=f.ms_index # Exclude loading the input table, already in memory for Python.
                f.db.close()
            trials[method].append(dict(setup_ms=init,queries_ms=elapsed,total_ms=init+elapsed,
                                       exact=sum(a==b for a,b in zip(answers,expected))))
            del f
        print('round',i+1,flush=True)
    medians={name:{k:statistics.median(x[k] for x in values) for k in values[0]} for name,values in trials.items()}
    print(medians,flush=True)
    program=methods['learned']()
    direct=methods['direct']()
    exact=0;nonempty=0;sample_trace=None;errors=[]
    counts=Counter()
    for q in all_queries:
        truth=controls.run(q)
        predicted=program.run(q)
        assert direct.run(q)==truth
        exact+=truth==predicted
        nonempty+=bool(truth)
        counts[len(truth)]+=1
        if truth!=predicted and len(errors)<10:errors.append(dict(q=q,truth=truth,predicted=predicted))
        if not sample_trace and len(truth)==5 and 3<=len(direct.where[q])<=8:
            frequencies=Counter(f for rev in direct.where[q] for f in direct.co[rev] if f!=q)
            if len(frequencies)<=24 and frequencies[truth[0]]>frequencies[truth[-1]]:
                steps=[];program.run(q,steps)
                sample_trace=dict(q=q,steps=steps,truth=truth,predicted=predicted,
                           frequencies=sorted(frequencies.items(),key=lambda kv:(-kv[1],kv[0])))
    summary=dict(frozen_sha256=sha256(path.read_bytes()).hexdigest(),
                 commits=len(set(r[1] for r in rows)),rows=len(rows),exact=exact,queries=len(all_queries),
                 nonempty=nonempty,answer_lengths=counts,errors=errors,example=sample_trace,
                 benchmark_queries=len(sample),trials=trials,medians=medians,sqlite_plan=plans)
    (ROOT/'results.json').write_text(json.dumps(summary,indent=2)+'\n')
    print(exact,len(all_queries),counts,sample_trace,flush=True)
if __name__=='__main__':test()
