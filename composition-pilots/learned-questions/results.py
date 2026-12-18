"""Recompute paired outcomes, verify all fitted programs and log resource use."""
import statistics as st
from core import *
from qsets import SEEDS, task, review_case, oracle
from qplan import banks
from verify_unix import amendment

CAP=48000
LEVELS=(12000,24000,36000,48000)
MODES=('six','random','designed','blind','blind_active','learned','learned_active')

def take(a,name):
    return a['six'] if name=='six' else a['outcomes'][name]

def passes(r,c=CAP):
    return r['verified'] and r['total_steps']<=c

def diff(items,lib,first,second):
    pos=[];neg=[];flip=0
    for row in items:
        a=row['arms'][lib]
        b,c=take(a,first),take(a,second)
        delta=int(passes(c))-int(passes(b))
        if delta==1:pos.append(row['tid'])
        if delta==-1:neg.append(row['tid'])
        flip+=c.get('query')!=b.get('query')
    return dict(gained=pos,lost=neg,net=len(pos)-len(neg),query_changes=flip)

def summary(items,lib,mode):
    aa=[t['arms'][lib] for t in items]
    rows=[take(a,mode) for a in aa]
    six=[a['six'] for a in aa]
    success=[passes(r) for r in rows]
    errors=[i for i,r in enumerate(six) if r['program'] and not r['verified']]
    caught=[i for i in errors if rows[i].get('rejected')]
    elig=[i for i,v in enumerate(aa) if len(v['paths'])>1]
    by_draw=Counter()
    by_group=Counter()
    for y,r in zip(success,items):
        by_draw[r['tid'].split('.')[0]]+=int(y)
        by_group[r['family']]+=int(y)
    spread=[]
    if mode!='six':
        for k in elig:
            x=decode(rows[k]['query'])
            spread.append(disagreement([predict(x,p) for p in aa[k]['paths']]))
    return dict(n=len(rows),within_budget=sum(success),uncapped=sum(r['verified'] for r in rows),
        exceeds=sum(r['total_steps']>CAP for r in rows),
        false_fits=sum(bool(r['program'] and not r['verified']) for r in rows),
        no_fit=sum(not r['program'] for r in rows),
        six_false=len(errors),caught=len(caught),replaced=sum(success[i] for i in caught),
        changes_from_six=diff(items,lib,'six',mode),
        no_fit_rescued=sum(success[i] and not x['program'] for i,x in enumerate(six)),
        replaced_by_another_error=sum(bool(x.get('rejected')) and not x['verified'] and bool(x['program']) for x in rows),
        draw=by_draw,group=by_group,
        budgets={v:sum(passes(r,v) for r in rows) for v in LEVELS},
        timed={v:sum(r['verified'] and r['total_ms']<=v for r in rows) for v in (10,25,50,75)},
        selection_ms=sum(r['total_ms']-r['ms']-r.get('oracle_ms',0.) for r in rows),
        online_ms=sum(r['total_ms'] for r in rows),
        median_ms=st.median(r['total_ms'] for r in rows),
        verify_ms=sum(r['verify_ms'] for r in rows),
        oracle_ms=sum(r.get('oracle_ms',0.) for r in rows),
        steps=sum(r['total_steps'] for r in rows),resynthesis_steps=sum(r['raw_steps'] for r in rows),
        proposals=sum(r['proposals'] for r in rows),end_search_ms=sum(r['ms'] for r in rows),
        question_bytes=sum(sum(map(len,decode(r['query'])[0])) for r in rows if 'query' in r),
        eligible=len(elig),average_split=st.mean(spread) if spread else None,
        separating=sum(s>0 for s in spread))

def validate(items):
    pools=banks()
    fixed=review_case()
    fits=alternatives=0
    for row in items:
        seed,j=map(int,row['tid'].split('.'))
        t=task(seed,j)
        assert row['code']==list(t.code) and row['shape']==t.shape
        labels=dict(zip(t.demos+t.guards,t.goals+t.truth,strict=True))
        for lib,a in row['arms'].items():
            paths=a['paths'];base=a['six']
            assert len(paths)<=12 and a['edits']['edits']<=256
            assert (not paths and not base['program']) or paths[0]==base['program']
            for path in paths:
                assert engine.run(t.demos,path)==t.goals
                alternatives+=1
            for mode in MODES:
                r=take(a,mode)
                x=decode(r['query']) if 'query' in r else None
                steps=r['raw_steps']
                if x:
                    assert x not in t.guards and x not in t.demos and len(x[0])==14
                    assert labels.setdefault(x,oracle(*x,t.code))==r['answer'].encode()
                    assert r['rejected']==bool(base['program'] and predict(x,base['program'])!=labels[x])
                    if mode=='designed':assert x==fixed
                    if mode=='random':
                        v=input_record(random.Random(seed*1000+j+233),14)
                        assert x==(v[0][:14],v[1])
                    if mode in ('blind','learned'):
                        assert x==pools[mode][0][a['selectors'][mode+'_active']['default']]
                    if mode.endswith('_active'):
                        s=a['selectors'][mode]
                        bank,order=pools[mode.split('_')[0]]
                        default=s['default']
                        if mode=='learned_active':assert default==order[0]
                        xx=[disagreement([predict(v,p) for p in paths]) for v in bank]
                        assert xx==s['spread']
                        assert s['choice']==max([default]+order,key=xx.__getitem__)
                        assert x==bank[s['choice']]
                        steps+=base['raw_steps']+a['edits']['primitive_steps']
                        if len(paths)>1:steps+=len(bank)*sum(map(len,paths))
                assert steps==r['total_steps'] and r['proposals']<=1600
                if r['program']:
                    fits+=1
                    assert engine.run(t.demos,r['program'])==t.goals
                    if x:assert predict(x,r['program'])==labels[x]
                    result=engine.run(t.guards,r['program'])
                    failed=[i for i,(y,tgt) in enumerate(zip(result,t.truth,strict=True)) if y!=tgt]
                    assert failed==r['errors'] and r['verified']==(not failed)
                else:assert not r['verified']
        assert row['unix']['count']==len(labels)
        # Each arm was inserted in a randomized order, so rebuild the stored digest
        # using that same insertion order.
        order=list(vocabularies())
        random.Random(seed*11+j).shuffle(order)
        original=dict(zip(t.demos+t.guards,t.goals+t.truth,strict=True))
        for lib in order:
            names=['random','designed','learned','learned_active','blind','blind_active']
            random.Random(seed+j).shuffle(names)
            for name in names:
                r=take(row['arms'][lib],name)
                original[decode(r['query'])]=r['answer'].encode()
        assert row['unix']['sha']==hashed(tuple(original.items()))
    return dict(fits=fits,programs_in_committees=alternatives,distinct_labels_per_task_sum=sum(r['unix']['count'] for r in items),
                reference_ms=sum(r['unix']['ms'] for r in items))

def main():
    amendment()
    items=list(chain.from_iterable(read(f'draw-{seed}.json') for seed in SEEDS))
    assert len(items)==len({r['tid'] for r in items})==180
    audit=validate(items)
    out=dict(audit=audit,vocabularies={})
    for lib in vocabularies():
        scores={m:summary(items,lib,m) for m in MODES}
        pairs={u+'_to_'+v:diff(items,lib,u,v) for u,v in [
            ('designed','learned_active'),('designed','learned'),('blind','learned'),
            ('blind_active','learned_active'),('learned','learned_active'),('random','learned'),
            ('random','learned_active'),('random','designed'),('blind','blind_active')]}
        out['vocabularies'][lib]=dict(metrics=scores,paired=pairs)
        print(lib,[(k,s['within_budget'],s['uncapped'],s['false_fits'],s['caught'],s['replaced']) for k,s in scores.items()])
    write('results.json',out)
    print(audit)

if __name__=='__main__':main()
