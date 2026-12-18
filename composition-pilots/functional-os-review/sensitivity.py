"""Randomize path-action order. One transfer goal, one slot order, 24 paired draws."""
from order import *
import random
def compare():
    rng=random.Random(727423)
    rows=[]
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        data=g.fixture(root,530779,False,False)
        task='distinct'
        ds={k:[row[0] for row in v] for k,v in data.items()}
        tests=[g.extra(root/str(i),764753,False,'test',i,False) for i in range(24)]
        ys=[g.goal(v,task) for v in data['ordinary']]
        queries=[g.goal(v,task)[1] for v in data['query']]
        truth=[g.goal(v,task)[1] for v in tests]
        for i in range(24):
            order=[a[2] for a in g.library(g.extended())['P']]
            rng.shuffle(order)
            runs={}
            for tag,pp in policies().items():
                # Deleting the new calls from the same permutation preserves all other ties.
                pp.lib['P'].sort(key=lambda op:order.index(op[2]))
                r=evaluate(pp,ds,ys,queries,tests,truth)
                runs[tag.split('_')[0]]=r
            rows.append(dict(order=order,runs=runs))
    dump('sensitivity',dict(task=task,seed=727423,rows=rows))
    print(g.Counter(tuple(r['success'] for r in x['runs'].values()) for x in rows))
if __name__=='__main__':compare()
