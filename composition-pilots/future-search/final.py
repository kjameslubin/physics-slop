"""Held-out comparison, run only with a valid freeze record."""
from screen import *
from lock import check
from suites import specs
SEEDS=(1009,2017)
def test_tasks():
    check()
    earlier={shape for split in ('history','calibrate','promote') for _,shape,_ in specs(split)}
    tasks=list(suite('final'))
    assert not earlier&{t.shape for t in tasks}
    assert len(set(t.code for t in tasks))==len(tasks)==48
    return tasks

def verify_inputs(tasks):
    tick=ms()
    checks=0;manifest=[]
    for t in tasks:
        for example,result in zip(t.demos+t.guards,t.goals+t.truth,strict=True):
            assert unix(example,t.code)==result,(t.tid,checks)
            checks+=1
        manifest.append(dict(tid=t.tid,code=t.code,shape=t.shape,family=t.family,
             demos=hashlib.sha256(repr(t.demos).encode()).hexdigest(),
             guards=hashlib.sha256(repr(t.guards).encode()).hexdigest(),
             goal_sizes=[len(x) for x in t.goals]))
    return dict(teacher_ms=ms()-tick,oracle_checks=checks,tasks=manifest)

def same(a,b):
    for left,right in zip(a,b,strict=True):
        for k in ('program','trace','proposals','raw_steps','macro_attempts','valid','expanded','scored','tid'):
            assert left[k]==right[k],(left['tid'],k)

def main():
    check()
    select=load('selection.json')
    tasks=test_tasks()
    inputs=verify_inputs(tasks)
    save('manifest.json',inputs)
    print('verified',inputs['oracle_checks'],'stdout labels',flush=True)
    arms={}
    for kind in RULES:
        for label,lib,backend in [('base',[],'macro'),('mined',select['experimental'],'macro'),
                                  ('hand',select['hand'],'macro'),('table',select['experimental'],'table')]:
            arms[kind+'_'+label]=(kind,lib,backend)
    assert len(select['experimental'])==3
    arms[select['rule']+'_dedup']=(select['rule'],HAND[3:6],'macro')
    p=policy()
    # Warm using a development task only.
    warm=next(suite('calibrate'))
    for kind,lib,backend in arms.values():fit_task(warm,pack(lib,73,backend),kind,p)
    report={}
    for seed in SEEDS:
        data,elapsed=timed(tasks,arms,p,seed)
        for kind in RULES:same(data[kind+'_mined'],data[kind+'_table'])
        save(f'test-{seed}.json',data)
        summary={a:metrics(rs) for a,rs in data.items()}
        report[seed]=dict(summary=summary,elapsed_ms=elapsed)
        for arm,s in summary.items():
            print(seed,arm,s['solves'],s['verified'],s['false_fits'],round(s['throughput'],2),s['curve'],flush=True)
    save('scores.json',report)
    check()

if __name__=='__main__':main()
