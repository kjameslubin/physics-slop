"""Post-test diagnostic only. Do the candidate sets contain a valid replacement?"""
from results import *

def inspect():
    amendment()
    audit=[]
    for seed in SEEDS:
        for j,item in enumerate(read(f'draw-{seed}.json')):
            a=item['arms']['screened']
            six=a['six']
            if not six['program'] or six['verified']:continue
            t=task(seed,j)
            assert item['tid']==t.tid
            ok=[i for i,p in enumerate(a['paths']) if engine.run(t.guards,p)==t.truth]
            assert 0 not in ok
            measures={}
            for m,r in a['outcomes'].items():
                inp=decode(r['query'])
                matches=[i for i,p in enumerate(a['paths']) if predict(inp,p)==r['answer'].encode()]
                survives=[i for i in matches if i in ok]
                measures[m]=dict(matches=matches,valid_survivors=survives,
                    correct_output=r['verified'],first_contradicted=r['rejected'])
            audit.append(dict(tid=t.tid,good=ok,results=measures))
    counts=dict(n=len(audit),has_valid=sum(bool(x['good']) for x in audit))
    for m in MODES[1:]:
        rs=[x['results'][m] for x in audit]
        counts[m]=dict(reject_all=sum(not a['matches'] for a in rs),
            recovered_without_valid=sum(r['correct_output'] and not x['good'] for x,r in zip(audit,rs)),
            would_pick_correct_first_survivor=sum(bool(a['matches']) and a['matches'][0] in a['valid_survivors'] for a in rs))
    write('rivals.json',dict(summary=counts,tasks=audit))
    print(counts)

def worked_example():
    seed=SEEDS[0]; j=1
    item=read(f'draw-{seed}.json')[j]
    t=task(seed,j)
    a=item['arms']['screened']
    wrong=take(a,'designed')['program']
    assert engine.run(t.demos,wrong)==t.goals
    data=dict(id=t.tid,target=t.code,original=a['six']['program'],alternative=wrong,
              learned_result=take(a,'learned_active')['program'],
              selector=a['selectors']['learned_active'],questions={})
    for m in ('random','designed','learned_active'):
        r=take(a,m)
        x=decode(r['query'])
        named=[(row.split() or [b''])[0] for row in x[0]]
        kept=[v.decode() for v in named if x[1][1] in v]
        distinct=list(dict.fromkeys(kept))
        y=r['answer'].splitlines()
        alt=predict(x,wrong).decode().splitlines()
        assert y==distinct[::-1] and alt==sorted(distinct,reverse=True)
        data['questions'][m]=dict(probe=r['query'],matching_fields=kept,correct=y,
                            wrong=alt,distinguishes=alt!=y,success=r['verified'])
    write('example.json',data)

if __name__=='__main__':
    inspect()
    worked_example()
