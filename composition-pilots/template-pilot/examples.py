from evaluate import *
from layouts import OFFSET,layout_cases
from scramble import scramble
def demo():
    for prefix,s,i in [('',17,67),('layout-',17,132),('scramble-',17,132)]:
        table=load(prefix+'scores.csv')
        results={r['arm']:r for r in table if int(r['seed'])==s and int(r['i'])==i}
        row=results['layout' if prefix else 'open']
        prog=list(map(int,row['result']))
        q=inputs(s+(OFFSET if prefix else 0),i-1,True)
        x=q[:2]
        for j in range(2):
            trajectory=[str(tuple(map(int,answer(prog[:k],x)[j]))) for k in range(8)]
            yield dict(run=prefix.strip('-') or 'initial',seed=s,i=i,example=j,program=name(prog),
                       inputs=str(tuple(map(int,x[j]))),answer=trajectory[-1],changes=' -> '.join(trajectory),
                       plain=results['plain']['steps'],open=results['open']['steps'],selected=row['steps'])
def paired():
    for prefix in ('','layout-','scramble-'):
        rows=load(prefix+'scores.csv')
        for s in (*map(str,SEEDS),'all'):
            subset=[r for r in rows if s=='all' or r['seed']==s]
            for group in ['all','probes','interleave','first_four','later','insert','observed','random']:
                part=[r for r in subset if group=='all' or
                     (group=='probes' and int(r['i'])>64) or (r['kind']=='weave' and
                     (group=='interleave' or (group in ['first_four','later'] and prefix and
                      (int(r['rank'])<=4)==(group=='first_four')))) or
                     r['kind']==group or (group=='observed' and r['kind']=='hole')]
                if not part:continue
                for arm in sorted({r['arm'] for r in rows}):
                    def total(a,k):
                        return sum(int(r[k]) for r in part if r['arm']==a)
                    n=len([r for r in part if r['arm']==arm])
                    yield dict(run=prefix.strip('-') or 'initial',seed=s,group=group,arm=arm,n=n,
                             via_library=total(arm,'library'),ms=total(arm,'ns')/1e6,steps=total(arm,'steps'),
                             time_vs_plain=total('plain','ns')/total(arm,'ns'),
                             steps_vs_plain=total('plain','steps')/total(arm,'steps'),
                             time_vs_open=total('open','ns')/total(arm,'ns'))
if __name__=='__main__':
    write('examples.csv',list(demo()))
    write('paired.csv',list(paired()))
