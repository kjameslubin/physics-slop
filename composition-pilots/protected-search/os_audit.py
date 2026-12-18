"""Check all saved programs. The extra names and extended search are post hoc."""
from os_check import *
from audit_run import clean

def main():
    seal()
    saved=load('os_results.json')
    machine=Machine();_=machine.freq
    names=list(saved['stats'])+['long_primitive']
    data=[]
    for k in range(5):
        requests=list(session(k))
        with tree(k) as (root,start):
            for extra in ([False,True] if k else [False]):
                if extra:
                    # Change the listing only. Every new file has the same final word.
                    for b in root.iterdir():
                        for v in ['one copy','two copy','three copy']:(b/v).touch()
                for j,(prefix,code) in enumerate(plans()):
                    original=saved['rows'][j]
                    teacher,_=interact(root,start,requests,prefix,True)
                    labels=[b'' if s[0] else reference(x,code) for s,x in teacher]
                    if not k:
                        (guess,local),cost=find_prefix(root,start,requests,[s[:2] for s,x in teacher])
                        assert clean(guess)==original['inferred'] and clean(cost)==clean(original['adapter'])
                        demo=tuple(x for s,x in local if not s[0])
                        goals=tuple(y for (s,x),y in zip(local,labels) if not s[0])
                        order=ORDER+997*j
                        stages=solve(machine,demo,goals,order)
                        assert clean(stages)==clean(original['stages'])
                        # Same primitive ordering as the original, but continue beyond
                        # 1600 proposals up to the common maximum work allowance.
                        r=E.search(E.initial(demo),E.bindings(demo),goals,E.pack(seed=order),
                            'blend',machine.w,budget=CAP//len(demo),width=8,depth=8)
                        ok=r['raw_steps']<=CAP
                        long=r['program'] if ok else None
                        ps={m:t['program'] for m,t in original['results'].items()}
                        ps['long_primitive']=long
                        data.append(dict(id=j,original={},extra={},long=long,long_work=min(r['raw_steps'],CAP)))
                        data[-1]['programs']=ps
                    else:
                        d=data[j]
                        live,ops=interact(root,start,requests,original['inferred'])
                        for method,p in d['programs'].items():
                            wrong=[i for i,((s,x),(target,_),y) in enumerate(zip(live,teacher,labels,strict=True))
                                    if s!=target or not p or (b'' if s[0] else predict(x,p))!=y]
                            if not extra and method!='long_primitive':
                                assert wrong==original['results'][method]['sessions'][k-1]
                            d['extra' if extra else 'original'].setdefault(method,[]).append(wrong)
        print('checked tree',k,flush=True)
    summary={}
    for m in names:
        before=[r['id'] for r in data if not any(r['original'][m])]
        lost=[i for i in before if any(data[i]['extra'][m])]
        summary[m]=dict(original=len(before),remaining=len(before)-len(lost),lost=lost)
    print(summary)
    save('os_replay.json',dict(stress='Add one copy, two copy and three copy to each directory after development.',
          replayed=24*48,summary=summary,records=data))
if __name__=='__main__':main()
