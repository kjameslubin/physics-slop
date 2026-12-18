"""Post hoc check of all accepted programs after inspecting one extra filter."""
from itertools import permutations
from results import *
from verify_unix import reference

def stress_cases():
    for args in ((b'AX',b'BY',b'CZ'),(b'ax',b'by',b'cz')):
        for a,b in permutations(args,2):
            yield ((a+b' '+b+b'\n',),args)

def main():
    amendment()
    checks=tuple(stress_cases())
    reuse=read('reuse.json')
    items=list(chain.from_iterable(read(f'draw-{s}.json') for s in SEEDS))
    targets={}
    for row in items:
        k=tuple(row['code'])
        if k not in targets:
            targets[k]=tuple(reference(x,k) for x in checks)
            assert targets[k]==tuple(oracle(*x,k) for x in checks)
    totals={}
    misses={}
    for lib in vocabularies():
        for policy_name in ('restart','reuse'):
            result=totals[lib+'/'+policy_name]={}
            for mode in (MODES if policy_name=='restart' else MODES[1:]):
                eligible=[];rejected={}
                for i,t in enumerate(items):
                    a=t['arms'][lib]
                    r=take(a,mode)
                    p=r['program']
                    if policy_name=='reuse':
                        record=reuse['details'][lib][mode][i]
                        if not record['passes']:continue
                        if record['index'] is not None:p=a['paths'][record['index']]
                    elif not passes(r):continue
                    eligible.append(t['tid'])
                    truth=targets[tuple(t['code'])]
                    pred=engine.run(checks,p)
                    if pred!=truth:
                        j=next(j for j in range(len(truth)) if pred[j]!=truth[j])
                        rejected[t['tid']]=dict(case=j,program=p,expected=truth[j].decode(),got=pred[j].decode())
                result[mode]=[len(eligible),len(eligible)-len(rejected)]
                misses[lib+'/'+policy_name+'/'+mode]=rejected
    print(totals)
    print(misses['screened/reuse/learned_active'])
    write('stress.json',dict(posthoc=True,cases=[[[v.decode() for v in x],[q.decode() for q in a]] for x,a in checks],
         unix_checks=len(checks)*len(targets),totals=totals,rejected=misses))
if __name__=='__main__':main()
