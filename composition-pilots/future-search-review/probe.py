"""Post hoc comparison of a single common example against another random one."""
import random, json
from dataclasses import replace
from replay import OUT,check_row
from suites import input_record,oracle,unix
from final import test_tasks, SEEDS
from screen import policy
from solve import fit_task,pack,load,run

def contrast():
    # Same input for every task. Each of three argument strings appears
    # alone and at each position within a longer token, in both edge columns.
    args=('ax','by','cz')
    rows=[]
    for j in range(4):
        def wrap(q):
            return (q,q+'k','k'+q,'k'+q+'k')[j]
        for k in range(3):
            left=wrap(args[k])
            right=wrap(args[(k+1)%3])
            mid=[args[(k+2)%3], 'lime',args[(k+2)%3].upper(),'blue'][j]
            rows.append(f'{left} {mid} {right}\n'.encode())
    rows.insert(5,rows[2])
    rows.insert(8,b'lake green salt\n')
    return tuple(rows), tuple(q.encode() for q in args)

def change(t,j,mode):
    if mode=='base':return t
    rnd=input_record(random.Random(192704+j),14)
    # Give both arms exactly the same number of rows for each task.
    x=contrast() if mode=='contrast' else (rnd[0][:14],rnd[1])
    assert len(x[0])==14 and x not in t.guards and x not in t.demos
    answer=oracle(*x,t.code)
    assert unix(x,t.code)==answer
    return replace(t,demos=t.demos+(x,),goals=t.goals+(answer,))

def main():
    data=test_tasks(); p=policy()
    trials={mode:[change(t,j,mode) for j,t in enumerate(data)] for mode in ('base','random','contrast')}
    records={}
    for seed in SEEDS:
        rows=records[seed]={}
        saved=load(f'test-{seed}.json')
        for tag,lib in [('blend_base',[]),('blend_mined',load('selection.json')['selected'])]:
            ref=saved[tag]
            cohort=rows[tag]={}
            for mode,ts in trials.items():
                runs=[fit_task(t,pack(lib,seed+997*j),'blend',p) for j,t in enumerate(ts)]
                if mode=='base':
                    for r,b in zip(runs,ref):check_row(r,b)
                detected=[j for j,r in enumerate(ref) if r['program'] and not r['valid'] and run(ts[j].demos,r['program'])!=ts[j].goals]
                rec=cohort[mode]=dict(solves=sum(r['valid'] for r in runs),false=sum(int(bool(r['program']) and not r['valid']) for r in runs),
                    exhausted=sum(r['program'] is None for r in runs),attempts=sum(r['proposals'] for r in runs),
                    primitive_steps=sum(r['raw_steps'] for r in runs),caught=detected,
                    gained=[j for j,(r,b) in enumerate(zip(runs,ref)) if r['valid'] and not b['valid']],
                    lost=[j for j,(r,b) in enumerate(zip(runs,ref)) if b['valid'] and not r['valid']])
                print(seed,tag,mode,rec,flush=True)
                rec['fits']=[{k:r[k] for k in ('valid','program','proposals','raw_steps')} for r in runs]
    (OUT/'probe.json').write_text(json.dumps(records,indent=2)+'\n')
if __name__=='__main__':main()
