"""All subsets of the frozen three calls and an unscreened training-only control."""
from replay import OUT,check_row
from solve import load,ROW,pack,fit_task
from screen import policy
from final import SEEDS,test_tasks
import json

def main():
    t=test_tasks(); p=policy()
    calls=load('selection.json')['selected']
    ranked=load('candidates.json')['eligible']
    first=[r['body'] for r in ranked if tuple(r['body']) not in ROW][:3]
    methods={''.join(chr(65+i) for i in range(3) if m & (1<<i)) or 'none':[calls[i] for i in range(3) if m & (1<<i)] for m in range(8)}
    methods['first_three_new']=first
    results={'definitions':methods,'orders':{}}
    print(methods,flush=True)
    for seed in SEEDS:
        log=load(f'test-{seed}.json')
        baseline={i for i,r in enumerate(log['blend_base']) if r['valid']}
        row=results['orders'][seed]={}
        for key,lib in methods.items():
            runs=[fit_task(task,pack(lib,seed+997*j),'blend',p) for j,task in enumerate(t)]
            if key in ('none','ABC'):
                for a,b in zip(runs,log['blend_base' if key=='none' else 'blend_mined'],strict=True):check_row(a,b)
            solved={j for j,r in enumerate(runs) if r['valid']}
            row[key]=dict(solved=len(solved),win=sorted(solved-baseline),loss=sorted(baseline-solved),
                          false=sum(int(bool(r['program']) and not r['valid']) for r in runs),
                          proposals=sum(r['proposals'] for r in runs),steps=sum(r['raw_steps'] for r in runs))
            print(seed,key,row[key],flush=True)
            row[key]['tasks']=[{k:r[k] for k in ('valid','program','trace','proposals','raw_steps')} for r in runs]
    (OUT/'calls.json').write_text(json.dumps(results,indent=2)+'\n')
if __name__=='__main__':main()
