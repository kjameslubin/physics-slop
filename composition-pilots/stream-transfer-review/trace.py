"""Locate where the three-filter paths leave the beam. One post hoc score check."""
from pathlib import Path
import sys,itertools,json,random
from collections import Counter
OUT=Path(__file__).resolve().parent
sys.path.insert(0,str(OUT.parent/'stream-transfer'))
from compare import build,SEEDS
from world import BASE, LEARNED, FUSED, apply,run
from guide import features,scores
from tasks import heldout,PIPELINES,oracle
from validate import load
import complete

def main():
    cases,targets=build()
    old=load('complete.json')['heuristic']
    libs=load('blind.json')['operators']
    ref={}
    for n in range(1,4):
        for comb in itertools.combinations(range(3),n):
            v=tuple(x for x,a in cases)
            for d in comb:
                for op in (f'arg{d}','has','keep'):
                    v=tuple(apply(op,x,args,Counter()) for x,(_,args) in zip(v,cases))
            ref[v]=''.join(map(str,comb))
    program_cache={}
    def test(task,seq):
        if seq is None:return 0
        k=(task,tuple(seq))
        if k not in program_cache:
            program_cache[k]=sum(run(seq,c)[0]==oracle(c,PIPELINES[task]) for _,c in heldout())
        return program_cache[k]
    result={}
    for mode in ('original','avoid_deficit'):
        result[mode]={}
        for name,ops in libs.items():
            report=result[mode][name]=dict(solved=0,attempts=0,B=[],failures=[])
            for i,seed in enumerate(SEEDS):
                rng=random.Random(seed)
                pri={op:rng.random() for op in BASE+LEARNED+FUSED}
                for goal,task in targets.items():
                    batch=[]; trace=[]
                    def inspect(v,target):
                        batch.append(ref.get(v))
                        return features(v,target)
                    def rank(vs,params):
                        before=scores(vs,params)
                        # For an integer goal, demote states that undershoot on
                        # any example. This is a soft preference, not a proof.
                        vals=[x-4*int(v[0] and v[3]>0) if mode=='avoid_deficit' else x for v,x in zip(vs,before)]
                        if task=='B':
                            order=sorted(range(len(vs)),key=vals.__getitem__,reverse=True)
                            trace.append({batch[k]:j+1 for j,k in enumerate(order) if batch[k] is not None})
                        batch.clear()
                        return vals
                    complete.features=inspect
                    complete.scores=rank
                    r=complete.find(cases,goal,sorted(ops,key=pri.get),None)
                    if mode=='original':
                        assert list(r['program'] or [])==(old[name][i][task]['program'] or [])
                        assert r['work']==old[name][i][task]['work']
                    hits=test(task,r['program'])
                    report['solved']+=int(hits==48)
                    report['attempts']+=r['work']['attempts']
                    if hits!=48:report['failures'].append([seed,task,hits])
                    if task=='B':
                        report['B'].append(dict(ranks=trace,seed=seed,program=r['program'],correct=hits,attempts=r['work']['attempts']))
            print(mode,name,report['solved'],report['attempts'],report['failures'])
            print(report['B'][0])
    (OUT/'trace.json').write_text(json.dumps(result,indent=2)+'\n')
if __name__=='__main__':main()
