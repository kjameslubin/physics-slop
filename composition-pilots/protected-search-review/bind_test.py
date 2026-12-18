"""Check equivariance to naming the three argument slots."""
from pathlib import Path
import sys, json, itertools, math, collections
OUT=Path(__file__).resolve().parent
SRC=OUT.parent/'protected-search'
sys.path.insert(0,str(SRC))
from compare import Machine,check,load,make,ORDER,oracle,first,Q,CAP,E,visible,assemble,MODES
def save(file,obj):
    (OUT/file).write_text(json.dumps(obj,indent=1)+'\n')
def ordinary(z):return json.loads(json.dumps(z))
def clean(x):return {k:v for k,v in ordinary(x).items() if k!='ms'}
ID=(0,1,2)
class Renamed(Machine):
    order=ID
    def __init__(self):
        super().__init__()
        self._translated={}
    def options(self,state,args,target,mode,choices):
        if self.order==ID or mode=='old' or isinstance(state[0],int):
            return super().options(state,args,target,mode,choices)
        inputs=tuple(tuple(a[i] for i in self.order) for a in args)
        opts=super().options(state,inputs,target,mode,choices)
        # Feed the reordered slots to the policy only, then translate every
        # action back to its original operands before execution and logging.
        mapped=[]
        for body,_,macro,lp in opts:
            key=(self.order,body)
            if key not in self._translated:
                action=tuple('arg'+str(self.order[int(k[-1])]) if k.startswith('arg') else k for k in body)
                self._translated[key]=(action,E.compile_call(action))
            code,fn=self._translated[key]
            mapped.append((code,fn,macro,lp))
        return mapped

def trials():
    q=Q.review_case()
    for packet in load('runs.json'):
        for row in packet['items']:
            j=row['j']
            family,shape,code,d,guards=make(j,row['domain'])
            assert tuple(row['code'])==code
            demos=d+(q,)
            goals=tuple(oracle(*x,code) for x in demos)
            truth=tuple(oracle(*x,code) for x in guards)
            yield row,demos,goals,guards,truth

def execute(m,t,old,early=('primitive','actions'),late=('wide_primitive','wide_mixed'),verify=False):
    row,d,g,h,y=t
    seed=ORDER+997*row['j']
    stages={'old':old}
    if not first(old):
        left=CAP-old['work']
        for name in early:stages[name]=m.walk(d,g,seed,name,limit=left)
        if not first(stages['primitive']):
            left-=stages['primitive']['work']
            for name in late:stages[name]=m.walk(d,g,seed,name,limit=left)
    if verify:
        for k,v in stages.items():assert clean(v)==clean(row['stages'][k]),(row['j'],k)
    results={}
    for name in (*early,*late):
        r=assemble(stages,name)
        p=r['program']
        if p:assert E.run(d,p)==g
        r['ok']=bool(p and E.run(h,p)==y)
        if p:r['path']=visible(stages[r['stage']]['solutions'][0]['trace'])
        del r['ms']
        if verify:assert r['ok']==row['results'][name]['ok']
        results[name]=r
    return results
def main():
    check()
    m=Renamed()
    saved=list(trials())
    runs={}
    for perm in itertools.permutations(ID):
        m.order=perm
        rows=[]
        for t in saved:
            row=t[0]
            r=execute(m,t,row['stages']['old'],verify=perm==ID)
            rows.append(dict(j=row['j'],domain=row['domain'],shape=row['shape'],results=r))
        tag=''.join(map(str,perm))
        runs[tag]=rows
        print(tag,{k:sum(row['results'][k]['ok'] for row in rows) for k in r},flush=True)
        print([(v['j'],v['domain'],int(v['results']['wide_mixed']['ok'])-int(v['results']['wide_primitive']['ok'])) for v in rows if v['results']['wide_mixed']['ok']!=v['results']['wide_primitive']['ok']],flush=True)
    check()
    save('bindings.json',runs)
if __name__=='__main__':main()
