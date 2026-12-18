"""Change one factor at a time, keeping the deterministic output score."""
import json,random
from complete import find
from compare import build,SEEDS
from world import ROOT

def main():
    cases,targets=build()
    langs=json.loads((ROOT/'blind.json').read_text())['operators']
    allops=list(dict.fromkeys(sum(langs.values(),[])))
    results={}
    for name,cache,finish in [('cache_only',True,False),('finish_only',False,True)]:
        results[name]={}
        for arm,vocab in langs.items():
            trials=[]
            for seed in SEEDS:
                rng=random.Random(seed)
                pri={op:rng.random() for op in allops}
                trials.append({k:find(cases,v,sorted(vocab,key=pri.get),None,cache=cache,finish=finish) for v,k in targets.items()})
            results[name][arm]=trials
    (ROOT/'controls.json').write_text(json.dumps(results,indent=2)+'\n')
if __name__=='__main__':main()
