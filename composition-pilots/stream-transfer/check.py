"""Verify the saved counts, replay demonstration policies, and test control equivalence."""
from collections import Counter
import json
import random
import numpy as np
from compare import build,SEEDS
from validate import experiments,load
from complete import find
from world import ROOT,BASE,LEARNED,FUSED,run

def main():
    result=load('validation.json')
    totals=Counter()
    cases,outputs=build()
    goals={k:o for o,k in outputs.items()}
    for method,arm,j,task,code,log in experiments():
        key=(method,arm)
        if not code:continue
        assert tuple(run(code,c)[0] for c in cases)==goals[task]
        stats=result['costs'][task][' '.join(code)]
        assert stats['cases']==48
        if stats['exact']==48:totals[key]+=1
        if any(op in LEARNED for op in code):
            assert stats['tool_calls']>0
    for m,arms in result['report'].items():
        for a,trials in arms.items():
            assert totals[m,a]==sum(len(r['solved']) for r in trials)
    # Two implementations must agree when both follow-up switches are off.
    original=load('directed.json')['runs']['heuristic']
    names=load('blind.json')['operators']
    for i,s in enumerate(SEEDS):
        rng=random.Random(s)
        pri={op:rng.random() for op in BASE+LEARNED+FUSED}
        for a,ops in names.items():
            for goal,out in goals.items():
                r=find(cases,out,sorted(ops,key=pri.get),None,cache=False,finish=False)
                old=original[a][i][goal]
                assert list(r['program'] or [])==(old['program'] or [])
                assert r['work']==old['work']
    print('All saved fits reproduce on the demonstrations. Verified held-out score totals and all 90 paired beam controls.')
if __name__=='__main__':main()
