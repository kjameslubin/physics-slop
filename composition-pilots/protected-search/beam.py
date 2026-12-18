"""A width-eight primitive pass and a separate learned beam on unanswered tasks."""
from shared import *
from teacher import features,parameters,predict_actions
import math

CAP=48000
K=12

class Machine:
    def __init__(self):
        self.calls=[tuple(x) for x in load('training.json')['calls']]
        self.w=policy()
        self.net=parameters()
        self.prim=[(c,E.compile_call(c),False) for c in E.ROW]
        self.mac=[(c,E.compile_call(c),True) for c in self.calls]

    def options(self,state,args,target,mode,choices):
        if mode=='old' or isinstance(state[0],int):
            return [(c,f,m,0.) for c,f,m in choices[isinstance(state[0],int)]]
        wide=mode.startswith('wide_')
        mode=mode.removeprefix('wide_')
        feats=features(state,args,target)
        p,q=predict_actions([feats],self.net)
        actions=[(*a,float(x)) for a,x in zip(self.prim,p[0])]
        actions.sort(key=lambda a:-a[-1])
        if mode in ('actions','mixed'):
            # Learned decision between emitting one primitive expression and
            # emitting a specific call. Zero or more calls may be proposed.
            dist=q[0] if mode=='actions' else (q[0]+np.r_[1.-sum(self.freq),self.freq])/2
            actions=[(c,f,m,s*float(dist[0])) for c,f,m,s in actions]
            actions.extend((*a,float(x)) for a,x in zip(self.mac,dist[1:]) if x>=.02)
            actions.sort(key=lambda a:-a[-1])
        elif mode=='frequency':
            # The same call budget, but an input-independent distribution.
            actions=[(c,f,m,s*.65) for c,f,m,s in actions]
            actions.extend((*a,float(x)) for a,x in zip(self.mac,self.freq) if x>=.02)
            actions.sort(key=lambda a:-a[-1])
        else:assert mode=='primitive'
        return [(c,f,m,math.log(max(.0001,s))) for c,f,m,s in actions[:20 if wide else 12]]

    def walk(self,demos,goals,seed,mode='old',calls=(),limit=CAP,many=False):
        start=ms()
        choices=E.pack(calls,seed)
        target=E.prepare(goals)
        args=E.bindings(demos)
        first=E.initial(demos)
        seen={first}
        queue=[(first,[()],0.)]
        work=attempts=expanded=macros=0
        fits=[];found=set()
        def done():
            return dict(ms=ms()-start,work=work,proposals=attempts,expanded=expanded,
                        macro_proposals=macros,solutions=fits)
        for depth in range(8):
            pool=[];vectors=[];index={}
            for state,parents,prior in queue:
                expanded+=1
                choices_here=self.options(state,args,target,mode,choices)
                for body,fn,macro,lp in choices_here:
                    price=len(args)*len(body)
                    if work+price>limit or (mode=='old' and attempts>=1600):return done()
                    z=tuple(fn(v,a) for v,a in zip(state,args))
                    work+=price;attempts+=1;macros+=int(macro)
                    step=(body,macro)
                    if z in seen:
                        if many and z in index:
                            # Paths in the same beam layer that reach the same
                            # visible state can share all subsequent execution.
                            aliases=pool[index[z]][1]
                            for par in parents:
                                if len(aliases)>=4:break
                                path=par+(step,)
                                if path not in aliases:aliases.append(path)
                        continue
                    if E.freeze(z[0])==goals[0] and E.output(z)==goals:
                        # Collect alternative answers BEFORE state deduplication.
                        for par in parents:
                            trace=par+(step,)
                            path=expand(p for p,_ in trace)
                            if path in found:continue
                            found.add(path)
                            fits.append(dict(program=path,trace=trace,work=work))
                            if not many or len(fits)>=K:return done()
                        continue
                    seen.add(z)
                    index[z]=len(pool)
                    value=.55*prior+lp
                    pool.append((z,[par+(step,) for par in parents],value))
                    vectors.append(E.measure(z,target))
            if not pool:return done()
            scores=E.score(vectors,'blend',self.w)
            if mode!='old':
                weight=.26 if mode.startswith('wide_') else .52
                scores=[v+weight*pool[k][2] for k,v in enumerate(scores)]
            selected=sorted(range(len(pool)),key=scores.__getitem__,reverse=True)[:8]
            queue=[pool[k] for k in selected]
        return done()

    @property
    def freq(self):
        if not hasattr(self,'_freq'):
            z=load('training.json')['summary']['counts']
            self._freq=np.asarray(z[1:])/sum(z)
        return self._freq

def first(run):
    return run['solutions'][0]['program'] if run['solutions'] else None

def visible(trace):
    return ' '.join(('['+' '.join(c)+']' if m else ' '.join(c)) for c,m in trace)

def candidates(machine,d,g,seed,initial,method):
    # The six-demo first fit is fixed. Neither alternative collector can use
    # the seventh answer. Both get the same hard ceiling, and report work.
    from core import rivals
    start=ms()
    if method=='edits':
        saved=initial['solutions'][0]
        paths,r=rivals(d,g,saved,seed)
        cost=initial['work']+r['primitive_steps']
    else:
        assert method=='beam'
        extra=machine.walk(d,g,seed,'primitive',limit=CAP-initial['work'],many=True)
        cost=initial['work']+extra['work']
        paths=list(dict.fromkeys([first(initial)]+[v['program'] for v in extra['solutions']]))[:K]
    return dict(paths=paths,work=cost,ms=initial['ms']+ms()-start)
