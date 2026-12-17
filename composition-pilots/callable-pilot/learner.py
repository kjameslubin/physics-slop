"""Program induction. No simulator, test data or target programs used here."""
from pathlib import Path
import sys
from time import perf_counter
from itertools import product
from dataclasses import dataclass, asdict

DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(DIR.parent / 'fork-pilot'))
from fit import model, train
import numpy as np

RAW = 13824
DENSE = 15360
LIMIT = .95
SCREEN = 4
KEEP = 4
SIZES = [48,96,96,16]


def name(program):
    return ' '.join('ABCE'[t//2]+str(t%2) for t in program) or 'id'


def expand(program, macro):
    return tuple(k for t in program for k in
                 ((t,) if t < 6 else tuple(a^(t%2) for a in macro)))


@dataclass
class Cost:
    calls: int = 0
    student_calls: int = 0
    decode: int = 0
    candidates: int = 0
    seconds: float = 0.
    train_macs: int = 0

    def fields(self):
        return dict(**asdict(self),macs=self.calls*RAW+self.student_calls*DENSE+self.train_macs,
                    decode_macs=self.decode*4096)

    def __add__(self, b):
        return Cost(**{k:x+getattr(b,k) for k,x in asdict(self).items()})


class Library:
    def __init__(self,w,macro=(),student=None):
        self.z=w['code_shared']
        self.norm=(self.z**2).sum(1)*.5
        self.p=[[w[f'shared{i}_{j}'] for j in range(6)] for i in range(3)]
        self.macro=tuple(macro)
        self.student=student

    def decode(self,h,cost):
        cost.decode+=len(h)
        return np.argmax(h@self.z.T-self.norm,axis=1)

    def step(self,h,uv,t,cost):
        # uv consists of two matrices with one row per example.
        j=t%2
        if t<6:
            cost.calls+=len(h)
            return model(self.p[t//2],np.hstack([h,uv[j]]))
        if self.student is not None:
            cost.student_calls+=len(h)
            return model(self.student,np.hstack([h,uv[j],uv[1-j]]))
        for a in self.macro:
            h=self.step(h,uv,a^j,cost)
        return h

    def run(self,program,inputs,cost):
        h,u,v=inputs
        for t in program:
            h=self.step(h,(u,v),t,cost)
        return h

    def grid(self,states,uv,t,cost):
        # For a fixed final call, run all parents in chunks. No intermediate decode.
        s=states.reshape(-1,16)
        out=np.empty_like(s)
        for first in range(0,len(s),4096):
            a=s[first:first+4096]
            slots=[np.tile(c,(len(a)//len(c),1)) for c in uv]
            out[first:first+len(a)]=self.step(a,slots,t,cost)
        return out.reshape(states.shape)

    def repeat_batch(self,programs,x,uv,cost):
        # At a fixed program position, batch candidates that call the same operator.
        h=np.repeat(x[None],len(programs),axis=0)
        for col in np.asarray(programs).T:
            for t in range(6):
                mask=(col==t)
                if mask.any():
                    h[mask]=self.grid(h[mask],uv,t,cost)
        return h


def best_ids(predictions,goal):
    mse=np.square(predictions-goal[None]).mean((1,2))
    return np.argsort(mse,kind='stable')[:KEEP]


def levels(lib,inputs,goal,max_depth,mode):
    """Yield a shortlist and cumulative screening work at each description length."""
    cost=Cost()
    start=perf_counter()
    x,u,v=[a[:SCREEN] for a in inputs]
    goal=goal[:SCREEN]
    alphabet=8 if mode=='promote' else 6
    frontier=x[None]
    for d in range(max_depth+1):
        if d==0:
            shortlist=[()]
            cost.candidates+=1
        elif mode=='repeat':
            if d==1:
                continue
            n=d//2
            progs=[p+gap+tuple(t^flip for t in p) for p in product(range(6),repeat=n)
                   for gap in product(range(6),repeat=d%2) for flip in (0,1)]
            preds=lib.repeat_batch(progs,x,(u,v),cost)
            shortlist=[progs[i] for i in best_ids(preds,goal)]
            cost.candidates+=len(progs)
        else:
            arr=np.empty((alphabet,len(frontier),SCREEN,16),'f')
            for t in range(alphabet):
                arr[t]=lib.grid(frontier,(u,v),t,cost)
            frontier=arr.reshape(-1,SCREEN,16)
            ids=best_ids(frontier,goal)
            shortlist=[tuple((int(i)//(alphabet**j))%alphabet for j in range(d)) for i in ids]
            cost.candidates+=len(frontier)
        cost.seconds+=perf_counter()-start
        yield d,shortlist,cost
        start=perf_counter()


def discover(lib,inputs,labels,budgets,max_depth,mode='raw'):
    """Reuse identical four-row screening work across budgets. Bill it to each."""
    check={m:Cost() for m in budgets}
    best={}
    done={}
    traces={m:[] for m in budgets}
    goal=lib.z[labels]
    for d,shortlist,screen in levels(lib,inputs,goal,max_depth,mode):
        for m in budgets:
            if m in done:
                continue
            tic=perf_counter()
            sub=[a[:m] for a in inputs]
            for p in shortlist:
                h=lib.run(p,sub,check[m])
                correct=int((lib.decode(h,check[m])==labels[:m]).sum())
                mse=float(np.square(h-goal[:m]).mean())
                key=(correct,-mse)
                if m not in best or key>best[m][0]:
                    best[m]=(key,p)
            check[m].seconds+=perf_counter()-tic
            (hit,err),p=best[m]
            total=screen+check[m]
            traces[m].append(dict(depth=d,best=name(p),hits=hit,mse=-err,**total.fields()))
            if hit/m>=LIMIT or d==max_depth:
                done[m]=dict(program=p,train_hits=hit,mse=-err,passed=hit/m>=LIMIT,
                             cost=total,depth=d,trace=traces[m])
        if len(done)==len(budgets):
            break
    return done


def fallback(first,raw):
    if first['passed']:
        return dict(first,fallback=False)
    winner=max([first,raw],key=lambda item:(item['train_hits'],-item['mse']))
    return dict(winner,cost=first['cost']+raw['cost'],fallback=True,
                trace=first['trace'],raw_trace=raw['trace'])


def fit_dense(inputs,targets,seed,distill=False):
    m=len(targets)
    b=256 if distill else min(m,64)
    epochs=80 if distill else 1024*b//m
    p,log=train(SIZES,np.hstack(inputs),targets,seed,epochs,b,.003)[epochs]
    assert log['forward_macs']==DENSE
    if not distill:
        assert log['updates']==1024
    return p,Cost(seconds=log['seconds'],train_macs=log['training_macs'])
