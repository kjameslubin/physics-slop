"""After seeing an ambiguous single-option rule, vary its guard. No test inputs here."""
from train import load,save,collect,make,observe,stream,apply
from language import wire
from copy import deepcopy
from synth import fit
from collections import Counter
from contextlib import ExitStack

def repair():
    records=collect()
    model=load('independent.json')
    corrected=deepcopy(model)
    log=[]
    for k,edit in model['edits'].items():
        if edit[0]!='insert' or edit[2][0] not in ('append','prepend'):continue
        examples=[(rows,t[k]) for rows,t in records]
        candidates=[]
        for j in range(len(records[0][0][0])):
            for v in sorted({wire(r[j]).hex() for rows,_ in examples for r in rows}):
                alt=deepcopy(model)
                alt['edits'][k][2][2:4]=[j,v]
                if all(apply(alt,k,r)==g for r,g in examples):
                    candidates.append(alt)
        guards=[(c['edits'][k][2][2],bytes.fromhex(c['edits'][k][2][3]).decode()) for c in candidates]
        if len(guards)<=1:continue
        # Try zero, one and any feasible numeric constants in the remaining guards as sizes.
        sizes={0,1}|{int(v) for j,v in guards if v.isdigit() and int(v)<65537}
        actions=[[('probe',n)] for n in sorted(sizes)]+[[('probe','D')],[('probe','D'),('a',1)]]
        with ExitStack() as scope:
            proposals=[]
            for entries in actions:
                p=scope.enter_context(make(entries));rows=list(stream(p))
                outputs=[apply(c,k,rows) for c in candidates]
                votes=Counter(outputs)
                score=len(outputs)**2-sum(z*z for z in votes.values())
                proposals.append((score,entries,p,rows,outputs))
            score,entries,p,rows,outputs=max(proposals,key=lambda x:x[0])
            if score:
                answer=observe(p,k)
                rule,traces=fit(examples+[(rows,answer)],model['base'])
                corrected['edits'][k]=rule
                log.append(dict(task=k,possible=guards,fixture=entries,answers=[s.decode() for s in outputs],
                                observed=answer.decode(),selected=rule,proposals=sum(t['proposals'] for t in traces)))
    save('guard-check.json',log)
    save('single-corrected.json',corrected)
    corrected['priority']=load('ordered.json')['priority']
    save('model.json',corrected)
    print(log,corrected)
if __name__=='__main__':repair()
