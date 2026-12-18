from beam import *
from holdout import DOMAINS,ORDER,patterns,make
from freeze import check

MODES=['primitive','actions','frequency','mixed']

def solve(m,d,g,order):
    firstpass=m.walk(d,g,order)
    stages={'old':firstpass}
    if first(firstpass):return stages
    modes=MODES.copy()
    random.Random(7913+order).shuffle(modes)
    remaining=CAP-firstpass['work']
    for mode in modes:
        stages[mode]=m.walk(d,g,order,mode,limit=remaining)
    if not first(stages['primitive']):
        remaining-=stages['primitive']['work']
        for mode in reversed(modes):
            key='wide_'+mode
            stages[key]=m.walk(d,g,order,key,limit=remaining)
    return stages

def assemble(stages,name):
    chain=['old']
    if name!='old' and name in stages:
        if name.startswith('wide_'):chain.append('primitive')
        chain.append(name)
    elif name.startswith('wide_') and 'primitive' in stages:chain.append('primitive')
    final=stages[chain[-1]]
    result=dict(work=sum(stages[p]['work'] for p in chain),ms=sum(stages[p]['ms'] for p in chain),
                program=first(final),stage=chain[-1],calls=0)
    if result['program']:
        result['calls']=sum(m for c,m in final['solutions'][0]['trace'])
    assert result['work']<=CAP
    return result

def rival_runs(m,d,g,order):
    initial=m.walk(d,g,order)
    a=dict(initial=initial)
    if first(initial):
        for method in ['edits','beam']:
            a[method]=candidates(m,d,g,order+112,initial,method)
    return a

def grade_rivals(rivals,d,g,question,y,good):
    initial=rivals['initial']
    rivals['ok']=good(first(initial))
    for method in ('edits','beam'):
        if method not in rivals:continue
        a=rivals[method];paths=a['paths']
        assert len(paths)<=K and len(set(paths))==len(paths)
        start=ms();choice=None
        for i,p in enumerate(paths):
            a['work']+=len(p)
            if a['work']>CAP:break
            if predict(question,p)==y:
                choice=i;break
        a['ms']+=ms()-start
        a['choice']=choice
        for p in paths:assert E.run(d,p)==g
        a['valid']=[i for i,p in enumerate(paths) if good(p)]
        a['solved']=choice in a['valid']

def evaluate(machine,j,q,verify=True):
    cache={};rows=[]
    domains=DOMAINS if j%2==0 else DOMAINS[::-1]
    for domain in domains:
        family,shape,code,demos,guards=make(j,domain)
        def label(x):
            if x not in cache:cache[x]=oracle(*x,code)
            return cache[x]
        goals=tuple(map(label,demos))
        order=ORDER+997*j
        rivals=rival_runs(machine,demos,goals,order)
        assert q not in guards+demos
        y=label(q)
        stages=solve(machine,demos+(q,),goals+(y,),order)
        methods=['old']+MODES+['wide_'+n for n in MODES]
        results={n:assemble(stages,n) for n in methods}
        # Guard results only enter after decisions are final.
        start=ms()
        truth=tuple(map(label,guards))
        checked={}
        def good(p):
            if not p:return False
            if p not in checked:checked[p]=E.run(guards,p)==truth
            return checked[p]
        for k,r in results.items():
            p=r['program']
            if p:assert E.run(demos+(q,),p)==goals+(y,)
            r['ok']=good(p)
            if k.startswith('wide_') and results['primitive']['program']:
                assert p==results['primitive']['program']
            if results['old']['program']:assert p==results['old']['program']
        grade_rivals(rivals,demos,goals,q,y,good)
        rows.append(dict(j=j,domain=domain,family=family,shape=shape,code=code,
                         demos=digest(demos),guards=digest(guards),check_ms=ms()-start,
                         stages=stages,results=results,rivals=rivals))
    start=ms()
    if verify:
        for x,y in cache.items():assert reference(x,code)==y,(j,code)
    return dict(items=rows,labels=len(cache),checksum=digest(tuple(cache.items())),unix_ms=ms()-start)

def main():
    print(check(),flush=True)
    m=Machine();_=m.freq
    q=Q.review_case()
    t=next(suite('history'))
    for mode in MODES:m.walk(t.demos,t.goals,ORDER,mode)
    data=[]
    for j in range(len(list(patterns()))):
        data.append(evaluate(m,j,q))
        if (j+1)%8==0:print('definitions',j+1,'unix checks',sum(r['labels'] for r in data),flush=True)
    check()
    save('runs.json',data)
    for domain in DOMAINS:
        rows=[i for x in data for i in x['items'] if i['domain']==domain]
        print(domain,{k:sum(t['results'][k]['ok'] for t in rows) for k in rows[0]['results']})

if __name__=='__main__':main()
