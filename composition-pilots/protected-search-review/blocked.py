"""Post hoc diagnostic. What could another pass recover after a false fit?"""
from transfer import *
def main():
    check()
    m=Machine()
    records={}
    for order,ts in [(ORDER,trials()),*((order,fresh(seed)) for seed,order in DRAWS)]:
        log=[]
        for row,d,g,h,truth in ts:
            seed=order+997*row['j']
            old=m.walk(d,g,seed)
            if not first(old):continue
            if E.run(h,first(old))==truth:continue
            # Hidden checks identify an error retrospectively. No error
            # location or target program goes into any candidate generation.
            left=CAP-old['work']
            r={'j':row['j'],'domain':row['domain'],'shape':row['shape'],'initial':first(old),'work':old['work'],'attempts':{}}
            p=m.walk(d,g,seed,'primitive',limit=left)
            for k in ('primitive','actions','wide_primitive','wide_mixed'):
                x=p if k=='primitive' else m.walk(d,g,seed,k,limit=left-(p['work'] if k.startswith('wide_') else 0))
                code=first(x)
                if code:assert E.run(d,code)==g
                ok=bool(code and E.run(h,code)==truth)
                r['attempts'][k]=dict(path=code,ok=ok,work=x['work'])
            log.append(r)
        records[order]=log
        print(order,len(log),{k:sum(r['attempts'][k]['ok'] for r in log) for k in ('primitive','actions','wide_primitive','wide_mixed')},'any',sum(any(v['ok'] for v in r['attempts'].values()) for r in log),flush=True)
    save('blocked.json',records)
if __name__=='__main__':main()
