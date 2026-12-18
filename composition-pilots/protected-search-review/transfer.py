"""Keep the learned weights and budgets fixed. Alter inputs and order, and test a gate control."""
from bind_test import *
import random
from holdout import patterns,text_case,DOMAINS,guard_cases,stress_cases,input_record
from teacher import features,predict_actions
# New demonstration draws, new held-out cases and new primitive orders.
DRAWS=((826011,2017),(842033,3571),(870052,4903))
EARLY=('primitive','actions')
LATE=('wide_primitive','wide_mixed','wide_frequency','wide_nogate')
class Control(Machine):
    def options(self,state,args,target,mode,choices):
        if mode!='wide_nogate' or isinstance(state[0],int):
            return super().options(state,args,target,mode,choices)
        # Identical to wide_frequency except for the 2% call veto.
        p,_=predict_actions([features(state,args,target)],self.net)
        options=[(*v,float(q)*.65) for v,q in zip(self.prim,p[0])]
        options.extend((*v,float(q)) for v,q in zip(self.mac,self.freq))
        options.sort(key=lambda item:-item[-1])
        return [(b,f,m,math.log(max(.0001,x))) for b,f,m,x in options[:20]]

def fresh(seed):
    q=Q.review_case()
    for j,(family,shape,code) in enumerate(patterns()):
        rng=random.Random(seed+997*j)
        gen=tuple(input_record(rng,n) for n in (9,12,14,17,19,23))
        windows=tuple(text_case(i,rng) for i in range(12))
        guards=tuple(guard_cases(rng,'final'))+tuple(Q.extra(seed+77901+j))+tuple(stress_cases())+windows[6:]
        assert len(guards)==52
        truth=tuple(oracle(*c,code) for c in guards)
        for domain,xs in zip(DOMAINS,[gen,windows[:6]]):
            demos=xs+(q,)
            assert not set(demos)&set(guards)
            goals=tuple(oracle(*c,code) for c in demos)
            yield dict(j=j,domain=domain,shape=shape),demos,goals,guards,truth

def run(m,t,order,original):
    row,d,g,h,y=t
    j=row['j']
    seed=order+997*j
    s={'old':m.walk(d,g,seed)}
    if not first(s['old']):
        left=CAP-s['old']['work']
        for k in EARLY:s[k]=m.walk(d,g,seed,k,limit=left)
        if not first(s['primitive']):
            left-=s['primitive']['work']
            for k in LATE:s[k]=m.walk(d,g,seed,k,limit=left)
    if original:
        for k,v in s.items():
            if k!='wide_nogate':assert clean(v)==clean(row['stages'][k])
    answer={}
    for k in ('old',*EARLY,*LATE):
        r=assemble(s,k)
        del r['ms']
        p=r['program']
        if p:
            assert E.run(d,p)==g
            r['path']=visible(s[r['stage']]['solutions'][0]['trace'])
        r['ok']=bool(p and E.run(h,p)==y)
        answer[k]=r
    return dict(j=j,domain=row['domain'],shape=row['shape'],results=answer)

def main():
    check()
    m=Control()
    stats={}
    for repeat,order in ((None,ORDER),*DRAWS):
        rows=[run(m,t,order,repeat is None) for t in (trials() if repeat is None else fresh(repeat))]
        key=str(repeat or 'original')
        stats[key]=rows
        print(key,flush=True)
        for k in rows[0]['results']:
            base='wide_primitive' if k.startswith('wide_') else 'primitive'
            cases=[v['results'][k] for v in rows]
            print(k,sum(r['ok'] for r in cases),sum(r['work'] for r in cases),sum(r['ok'] and r['calls']>0 for r in cases),
                  [(v['domain'],v['j'],int(v['results'][k]['ok'])-int(v['results'][base]['ok'])) for v in rows if v['results'][k]['ok']!=v['results'][base]['ok']],flush=True)
    check()
    save('transfer.json',stats)
if __name__=='__main__':main()
