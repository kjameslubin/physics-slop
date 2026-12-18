from pathlib import Path
import json,random,time
from machine import synthesize,tune
from reference import Teacher
ROOT=Path(__file__).resolve().parent

def batch(key,seed):
    rows=json.loads((ROOT/(key+'.json')).read_text())
    qs=sorted({r[2] for r in rows})
    random.Random(seed).shuffle(qs)
    return rows,qs

if __name__=='__main__':
    rows,queries=batch('fit',721)
    t=time.perf_counter()
    teacher=Teacher(rows)
    program,log=synthesize(rows,queries,teacher.run)
    log['fit_ms']=(time.perf_counter()-t)*1000
    print(log,flush=True)
    rows,queries=batch('tune',722)
    t=time.perf_counter()
    chosen,trials=tune(rows,program,queries[:128])
    log.update(cache=chosen,program=program,trials=trials,tune_ms=(time.perf_counter()-t)*1000)
    print(chosen,trials)
    (ROOT/'frozen.json').write_text(json.dumps(log,indent=2)+'\n')
