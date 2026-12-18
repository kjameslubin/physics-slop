"""Replay the frozen decisions. Ignore elapsed time, compare every other field."""
from core import *
import train, evaluate
from verify_unix import amendment

def stable(x):
    if isinstance(x,(list,tuple)):return [stable(v) for v in x]
    if isinstance(x,dict):
        return {k:stable(v) for k,v in x.items() if k!='ms' and not k.endswith('_ms')}
    return x

def main():
    amendment()
    rows,_=train.collect()
    assert stable(rows)==stable(read('prior.json'))
    bank=train.evolve(rows)
    bank.update(prior_tasks=len(rows),prior_fits=sum(bool(r['paths']) for r in rows))
    assert stable(bank)==stable(read('bank.json'))
    print('all prior fits and 16 evolutionary histories reproduced',flush=True)
    pools=evaluate.banks();fixed=evaluate.review_case();w=policy()
    n=0
    for seed in evaluate.SEEDS:
        stored=read(f'draw-{seed}.json')
        for j,row in enumerate(stored):
            t=evaluate.task(seed,j)
            for name,lib in vocabularies().items():
                repeat=evaluate.run_one(t,seed,j,pools,fixed,w,lib)
                assert stable(repeat)==stable(row['arms'][name]),(seed,j,name)
                n+=len(repeat['outcomes'])+1
        print(seed,n,'syntheses matched cumulatively',flush=True)
    amendment()
    write('reproduction.json',dict(prior=len(rows),histories=len(bank['bank']),syntheses=n,
        scope='Same implementation. All query plans, programs, outcomes and work counts matched. Excludes time.',
        files={k:engine.digest(HERE/k) for k in ['freeze.json','amendment.json','bank.json','prior.json',
               *[f'draw-{s}.json' for s in evaluate.SEEDS]]}))

if __name__=='__main__':main()
