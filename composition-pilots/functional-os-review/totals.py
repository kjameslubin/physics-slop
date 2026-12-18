"""Summarize paired costs and check the effect of removing the test gate from mining."""
from order import *
from collections import defaultdict,Counter
def read(name):return json.loads((here/(name+'.json')).read_text())
def no_test():
    sources=defaultdict(set)
    def credit(task,record):
        j=record['winner']
        if j is None:return
        code=record['fits'][j]['code']
        for a,b in zip(code,code[1:]):
            if all(v.startswith('f') and v[1:].isdigit() for v in (a,b)):
                sources[a,b].add(task)
    for i in (0,1):
        credit('project',g.read(f'trial-82507-{i}.json')['experiments']['ordinary']['runs']['defined'])
    for v in g.read('transfer.json'):credit(v['task'],v['runs']['defined'])
    result=[(list(pair),sorted(tasks)) for pair,tasks in sorted(sources.items()) if len(tasks)>=2]
    assert result==g.mine_pairs()
    return result
def main():
    fresh=read('fresh')['rows']
    early=read('early')['rows']
    chal=read('challenge')['transfer']
    old=g.read('growth.json')['rows']
    combined={'original':[dict(task=r['task'],flip=r['flip'],runs={n:r[n] for n in ('base','expanded')}) for r in old],
              'forward':read('forward')['rows'],'recent':read('recent')['rows'],'fresh':fresh}
    table={}
    for name,rows in combined.items():
        table[name]={}
        for tag in rows[0]['runs']:
            a,b=[[r['task'] for r in rows if r['flip']==f and r['runs'][tag]['success']] for f in (False,True)]
            assert a==b
            table[name][tag]=a
    libs=policies()
    for row in early:
        def expand(tag):
            code=row['runs'][tag]['fits'][0]['code']
            return g.flattened(g.compile_words(libs[tag].lib,code))
        assert expand('base_recent')==expand('plus_recent')
    costs={}
    novel=['direct','dirs','labels','distinct','casefold','lines']
    for tag in fresh[0]['runs']:
        hardened=[x for x in chal if x['method']==tag]
        lists=[[x['task'] for x in hardened if x['flip']==f and x['all24'] and x['ordinary']] for f in (False,True)]
        assert lists[0]==lists[1]
        rr=[r['runs'][tag] for r in fresh if r['task'] in novel]
        total=dict(passed_both=lists[0],attempts=sum(r['attempts'] for r in rr),cost=sum((Counter(r['costs']) for r in rr),Counter()))
        if not tag.endswith('10k'):
            restricted=[]
            for r0,r1 in zip(fresh,early):
                if r0['task'] not in novel:continue
                assert (r0['task'],r0['flip'])==(r1['task'],r1['flip'])
                first=r1['runs'][tag]
                assert first['fits']==r0['runs'][tag]['fits'][:1]
                h=next(x for x in hardened if x['flip']==r1['flip'] and x['task']==r1['task'])
                passed=first['first'] and h['correct_by_fit'][0]==24
                assert passed==(r0['task'] in lists[0])
                restricted.append(dict(task=r0['task'],flip=r0['flip'],passed=passed,charged=first['attempts'] if passed else 24000,
                                       attempts=first['attempts'],inner=first['costs']['inner']))
            total.update(first_fit=restricted,capped_attempts=sum(x['charged'] for x in restricted),
                         correct_attempts=sum(x['attempts'] for x in restricted if x['passed']),
                         correct_inner=sum(x['inner'] for x in restricted if x['passed']))
        costs[tag]=total
    sens=Counter(tuple(v['success'] for v in r['runs'].values()) for r in read('sensitivity')['rows'])
    summary=dict(same_expanded_first_fits=len(early),scores=table,six_other_goals=costs,mined_without_test_outcomes=no_test(),
                 randomized={str(k):v for k,v in sens.items()})
    dump('totals',summary)
    for k,v in costs.items():print(k,{a:b for a,b in v.items() if a!='first_fit'})
    print(summary['randomized'])
if __name__=='__main__': main()
