"""Post hoc control. Continue one primitive search without the old proposal cap."""
from compare import *
def main():
    check()
    q=Q.review_case()
    results=[]
    w=policy()
    for x in load('runs.json'):
        for item in x['items']:
            j,domain=item['j'],item['domain']
            _,_,code,d,h=make(j,domain)
            d=d+(q,)
            y=tuple(oracle(*case,code) for case in d)
            tick=ms()
            r=E.search(E.initial(d),E.bindings(d),y,E.pack(seed=ORDER+997*j),
                      'blend',w,budget=CAP//len(d),depth=8,width=8)
            elapsed=ms()-tick
            p=r['program'] if r['raw_steps']<=CAP else None
            if item['results']['old']['program']:assert list(p)==item['results']['old']['program']
            solved=bool(p and E.run(h,p)==tuple(oracle(*case,code) for case in h))
            results.append(dict(j=j,domain=domain,program=p,solved=solved,
                                steps=min(r['raw_steps'],CAP),ms=elapsed,over=r['raw_steps']>CAP))
    save('extra_control.json',results)
    print([(d,sum(r['solved'] for r in results if d==r['domain'])) for d in DOMAINS],
          sum(r['steps'] for r in results),sum(r['over'] for r in results))
if __name__=='__main__':main()
