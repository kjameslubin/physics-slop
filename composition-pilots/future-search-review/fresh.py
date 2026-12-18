"""Repeat on fresh draws of the SAME 48 task specifications. No tuning on these draws."""
import hashlib, json, random
from dataclasses import replace
from replay import OUT
from solve import pack,fit_task,load,run
from suites import input_record,oracle,guard_cases,unix
from final import test_tasks
from screen import policy
from probe import contrast
SEEDS=(491701,491702,491703,491704)
ORDER=1009
def families():
    # Reuse common fixed guards, resample all six demos and 12 generated guards.
    # Two extra checks stress single-row inputs and discarding boundary records.
    for seed in SEEDS:
        trials={'six':[],'seventh_random':[],'seventh_contrast':[]}
        for j,t in enumerate(test_tasks()):
            rng=random.Random(seed*100+j)
            demos=tuple(input_record(rng,n) for n in (9,12,14,17,19,23))
            guards=tuple(guard_cases(rng,'final'))
            args=(b'ax',b'by',b'cz')
            edge=(((b'ax by cz\n',),args),((b'ax by cz\n',b'ink gray\n',b'ax by cz end\n'),args))
            assert len(guards)==20 and guards[:12]!=t.guards[:12] and demos!=t.demos
            extra=input_record(rng,14)
            cases={'six':demos,'seventh_random':demos+((extra[0][:14],extra[1]),),'seventh_contrast':demos+(contrast(),)}
            targets=lambda inputs:tuple(oracle(row,a,t.code) for row,a in inputs)
            full=guards+edge
            truth=targets(full)
            for name,x in cases.items():
                assert not set(x)&set(full)
                trials[name].append(replace(t,demos=x,goals=targets(x),guards=full,truth=truth))
        yield seed,trials

def main():
    p=policy()
    out={}
    for seed,trials in families():
        rec=out[seed]={}
        for arm,lib in [('base',[]),('mined',load('selection.json')['selected'])]:
            rec[arm]={}
            for name,ts in trials.items():
                fits=[]
                for j,t in enumerate(ts):
                    r=fit_task(t,pack(lib,ORDER+997*j),'blend',p)
                    code=r['program']
                    ok20=bool(code and run(t.guards[:20],code)==t.truth[:20])
                    fits.append(dict(tid=t.tid,fit=code,ok20=ok20,ok22=r['valid'],proposals=r['proposals'],steps=r['raw_steps']))
                row=rec[arm][name]=dict(solved20=sum(x['ok20'] for x in fits),solved22=sum(x['ok22'] for x in fits),
                        false22=sum(bool(x['fit']) and not x['ok22'] for x in fits),
                        steps=sum(x['steps'] for x in fits),proposals=sum(x['proposals'] for x in fits))
                print(seed,arm,name,row,flush=True)
                row['fits']=fits
    (OUT/'fresh.json').write_text(json.dumps(out,indent=2)+'\n')
if __name__=='__main__':main()
