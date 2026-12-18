"""New draws, same tasks. Compare selection at a common fallback and under both answer policies."""
from crosscheck import *
from core import fit, rivals, choose
DRAWS=(970417,970418,970419)
LIBS=('screened','primitive')

def plans(a,seed,j,bank,anchor):
    # Plans are fixed before the new answers. Reproduce each original tie rule.
    h=seed*1000+j
    pos,rank=bank['learned']
    neg,_=bank['blind']
    order=list(range(16))
    static=random.Random(h+302).randrange(16)
    priority=[static]+[k for k in order if k!=static]
    plan={'fixed':(anchor,0)}
    def add(key,options,indices):
        idx,log=choose(a,options,indices)
        plan[key]=(options[idx],log['primitive_steps'])
    add('learned',pos,rank)
    add('blind',neg,priority)
    # Identical fallback and tie policy, same 15 initial index pairs, same 16 slots.
    for k,b in [('learned_fixed',pos),('blind_fixed',neg)]:
        add(k,[anchor]+b[:15],order)
    return plan

def main():
    confirmed()
    v=vocabularies();p=policy();bank=banks(); anchor=review_case()
    test=tuple(stress_cases())
    out=[]
    for seed in DRAWS:
        assert seed not in SEEDS
        for j in range(60):
            t=task(seed,j)
            for name in LIBS:
                pack=engine.pack(v[name],ORDER+997*j)
                six=fit(t.demos,t.goals,pack,p)
                paths,expense=rivals(t.demos,t.goals,six,seed*1000+j+107)
                active_cost=six['raw_steps']+expense['primitive_steps']
                options=plans(paths,seed,j,bank,anchor)
                fits={}
                trials={}
                for label,(q,selection) in options.items():
                    assert len(q[0])==14 and q not in t.guards+t.demos+test
                    if q not in fits:
                        y=oracle(*q,t.code)
                        r=fit(t.demos+(q,),t.goals+(y,),pack,p)
                        fits[q]=(y,r)
                    # Shared deterministic calculations across arms are fully charged to each arm.
                    y,r=fits[q]
                    work=selection+active_cost
                    survivor=None
                    for i,b in enumerate(paths):
                        work+=len(b)
                        if predict(q,b)==y:
                            survivor=i
                            break
                    if survivor is None:work+=r['raw_steps']
                    trials[label]=dict(fixed=q==anchor,index=survivor,
                        restart=dict(code=r['program'],cost=r['raw_steps']+(0 if label=='fixed' else active_cost+selection)),
                        keep=dict(code=r['program'] if survivor is None else paths[survivor],cost=work))
                # Apply hidden checks only after every decision has been fixed.
                verified={}
                for label,record in trials.items():
                    q=options[label][0]
                    for key in ('restart','keep'):
                        value=record[key]
                        code=tuple(value['code'] or ())
                        if code:
                            assert predict(q,code)==fits[q][0] and engine.run(t.demos,code)==t.goals
                        if code not in verified:
                            basic=bool(code and engine.run(t.guards,code)==t.truth)
                            strict=basic and all(predict(c,code)==oracle(*c,t.code) for c in test)
                            verified[code]=(basic,strict)
                        value['ok34'],value['ok46']=verified[code]
                        value['passed']=value['ok46'] and value['cost']<=CAP
                out.append(dict(tid=t.tid,group=t.family,lib=name,paths=len(paths),plans=trials))
        print('completed',seed,flush=True)
    save('fresh',out)
    summary={}
    for lib in LIBS:
        group=[r for r in out if r['lib']==lib]
        summary[lib]={}
        for key in ('restart','keep'):
            summary[lib][key]={}
            for label in out[0]['plans']:
                rows=[r['plans'][label][key] for r in group]
                scores=[sum(z['passed'] for z in rows[i:i+60]) for i in (0,60,120)]
                stat=dict(per_draw=scores,passes=sum(scores),work=sum(z['cost'] for z in rows),
                    over=sum(z['cost']>CAP for z in rows),basic=sum(z['ok34'] for z in rows),
                    strict=sum(z['ok46'] for z in rows),different=sum(not r['plans'][label]['fixed'] for r in group))
                summary[lib][key][label]=stat
                print(lib,key,label,stat,flush=True)
    save('fresh-summary',summary)
if __name__=='__main__':main()
