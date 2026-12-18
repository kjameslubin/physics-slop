"""Reconstruct the extra observations that depend on argument order."""
from experiment import *
from allocate import Evidence
def show(flip):
    with tempfile.TemporaryDirectory() as tmp:
        rows=[make(Path(tmp)/str(i),SEEDS[0],flip,i) for i in range(8)]
        y=[reference(row,'config','sorted_distinct') for row in rows[:6]]
        ds=[row[0] for row in rows]
        obs=Evidence(y);details=[]
        initial=start(ds)
        def watch(z,path):
            obs.observe(z,path)
            details.append(dict(at=i,code=[a[2] for a in path],best=obs.best.copy()))
        it=stream(ds,y,initial,BASE,Counter(),observe=watch)
        for i in range(1,33):next(it)
        return details
if __name__=='__main__':
    data=[show(f) for f in (False,True)]
    for x in data:print([(v['at'],v['code'],round(v['best'][3],3)) for v in x if v['at']>=25])
    write('trace.json',data)
