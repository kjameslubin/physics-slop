"""Give primitive-only breadth-first search roughly the slowest learned run's time."""
import random,json
from search import search
from compare import build, SEEDS
from world import BASE,ROOT
if __name__=='__main__':
    cases,targets=build()
    results=[]
    for seed in SEEDS:
        rng=random.Random(seed)
        pri={k:rng.random() for k in BASE}
        r=search(cases,targets,sorted(BASE,key=pri.get),450000,unique=90000)
        print(seed,r['work']['attempts'],r['depth'],r['unique'],round(r['seconds'],3),list(r['matched']),flush=True)
        results.append(r)
    (ROOT/'extended.json').write_text(json.dumps(results,indent=2)+'\n')
