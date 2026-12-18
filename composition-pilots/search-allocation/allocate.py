"""Two suspended searches sharing a single charged proposal cap."""
from engine import *
from math import sqrt,exp
POINTS=(32,128,512,2048,8192,12000)
FEATURES=('exact','near','variation','text','case','prefix')
class Evidence:
    def __init__(self,goals):
        self.kind=goals[0][0]
        self.ys=[y[1] for y in goals]
        self.n=len(goals)
        self.seen=set()
        self.best=[0.]*len(FEATURES)
        if self.kind=='I':
            self.avg=sum(self.ys)/self.n
            self.spread=sqrt(sum((y-self.avg)**2 for y in self.ys))
        else:
            self.targets=[set(y) if self.kind=='SS' else {y[-1] if self.kind=='P' else y} for y in self.ys]
    def observe(self,z,path):
        t=z[0][0]
        if self.kind=='I':
            if t not in ('I','PP','SS'):return
            xs=tuple(v[1] if t=='I' else len(v[1]) for v in z[:self.n])
            if xs in self.seen:return
            self.seen.add(xs)
            mean=sum(xs)/self.n
            norm=sqrt(sum((x-mean)**2 for x in xs))*self.spread
            exact=sim=cov=0.
            for x,y in zip(xs,self.ys):
                exact+=x==y
                sim+=1-abs(x-y)/max(abs(x),abs(y),1)
                cov+=(x-mean)*(y-self.avg)
            self.best[0]=max(self.best[0],exact/self.n)
            self.best[1]=max(self.best[1],sim/self.n)
            if norm>0:self.best[2]=max(self.best[2],cov/norm)
        elif t in ('S','P','SS','PP'):
            vs=tuple(s[1] for s in z[:self.n])
            if vs in self.seen:return
            self.seen.add(vs)
            normal=fold=prefix=0.
            for val,target,y in zip(vs,self.targets,self.ys):
                if t=='SS':names=set(val)
                elif t=='PP':names={p[-1] for p in val if p}
                elif t=='S':names={val}
                else:names=set(val[-1:])
                normal+=len(names&target)/max(1,len(target))
                fold+=len({v.lower() for v in names}&{v.lower() for v in target})/max(1,len(target))
                if self.kind=='P' and t=='P':
                    same=0
                    for a,b in zip(val,y):
                        if a!=b:break
                        same+=1
                    prefix+=same/max(len(y),len(val),1)
            for j,v in enumerate((normal,fold,prefix),3):
                self.best[j]=max(self.best[j],v/self.n)
class Lane:
    def __init__(self,ds,y,state,path,stats,record):
        self.used=0;self.done=False
        self.obs=Evidence(y) if record else None
        self.it=stream(ds,y,state,BASE,stats,prefix=path,observe=self.collect if record else None)
        self.horizon=0
    def collect(self,z,path):
        if self.used<512:self.obs.observe(z,path)
    def move(self,end,remaining):
        if self.done:return None
        n,sol,self.done=consume(self.it,min(end-self.used,remaining))
        self.used+=n
        return sol
def probability(diff,params):
    value=float(np.dot(diff,params))
    return 1/(1+exp(-max(-40,min(40,value))))
def allocate(ds,y,method,weights=None):
    clock=perf_counter()
    initial=start(ds);stats=Counter();events=[];spent=0;viable=[]
    # Charge both argument bindings even though only one normally works.
    for a in SHORT:
        spent+=1
        z=advance(ds,initial,a,len(y))
        if match(z,y):return result(ds,spent,(a,),stats,clock)
        if z:viable.append((z,(a,)))
    if len(viable)!=1:
        it=stream(ds,y,initial,PAIR,stats)
        n,p,_=consume(it,CAP-spent)
        return result(ds,spent+n,p,stats,clock)
    record=method in ('train','learn','rule')
    lanes=[Lane(ds,y,x,p,stats,record) for x,p in [(initial,()),viable[0]]]
    def finish(path,i):
        r=result(ds,spent,path,stats,clock)
        r.update(lanes=[b.used for b in lanes],winner=i,events=events)
        assert sum(r['lanes'])+2==spent
        return r
    def move(i,end):
        nonlocal spent
        lane=lanes[i];before=lane.used
        p=lane.move(end,CAP-spent)
        spent+=lane.used-before
        if p:return finish(p,i)
        if spent>=CAP:return finish(None,None)
    if method in ('even','train'):
        # Training labels are first-fit race outcomes. All checkpoints
        # have equal effort in the two lanes before deciding who is ahead.
        for end in range(32,CAP//2+1,32):
            for i in (0,1):
                win=move(i,end)
                if win:return win
            if record and end in POINTS[:3]:
                events.append(dict(at=end,x=[v.obs.best.copy() for v in lanes]))
    else:
        for i in (0,1):
            win=move(i,32)
            if win:return win
        k=0
        while k<len(POINTS)-1:
            p=.5
            if record:
                x=[v.obs.best.copy() for v in lanes]
                diff=np.subtract(x[1],x[0])
                if method=='learn':p=probability(diff,weights)
                else:
                    # Compare the strongest exact cardinality, name or prefix evidence.
                    score=lambda v:max(v[0],v[3],v[4],v[5])
                    margin=score(x[1])-score(x[0])
                    p=.5 if abs(margin)<1.e-9 else (1. if margin>0 else 0.)
            elif method=='favor_current':p=0.
            elif method=='favor_call':p=1.
            lead=int(p>.5)
            k=min(len(POINTS)-1,k+(2 if abs(p-.5)>=.30 else 1))
            end=POINTS[k]
            events.append(dict(end=end,p=p,lead=lead,**({'x':x} if record else {})))
            for i in (lead,1-lead):
                win=move(i,end)
                if win:return win
    for i in (0,1):
        win=move(i,CAP)
        if win:return win
    return finish(None,None)
