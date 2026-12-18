"""Typed forward synthesis. Every valid operation competes from the first step."""
from guide import *
from worlds import answer
import re

def solve(policy,demos,goals,witnesses=(),width=144,budget=20000,depth=13,k=12,learned=True):
    start=ms()
    disks=list(demos)+list(witnesses)
    for d in disks:d.cost.clear();d.cache.clear()
    initial=tuple(('P',d.start,d.start) for d in disks)
    queue=[(initial,[],policy.start,0.)]
    seen={initial};fits=[];chosen=set()
    use_cwd=len(goals[0])==3
    n=len(goals);work=0;layers=[]
    def finish():
        return dict(fits=fits,attempts=work,elapsed_ms=ms()-start,layers=layers,
                    costs=dict(sum([d.cost for d in disks],Counter())))
    for level in range(depth):
        if not queue:break
        scores=policy.ranks([(x,h) for x,prog,h,value in queue],goals) if learned else None
        choices=[]
        for j,(states,program,h,prior) in enumerate(queue):
            src=states[0][0]
            items=policy.lib[src]
            ids=[policy.ids[src,a[2]] for a in items]
            if learned:logp=np.log(np.maximum(1e-8,soft(scores[j:j+1,ids])[0]))
            for m,(action,idx) in enumerate(zip(items,ids)):
                rank=.82*prior+float(logp[m]) if learned else 0.
                choices.append((rank,j,action,idx))
        if learned:choices.sort(key=lambda x:-x[0])
        pool=[];pending=set()
        for rank,j,action,idx in choices:
            if work>=budget:return finish()
            work+=1
            states,program,h,prior=queue[j]
            z=[]
            for i,d in enumerate(disks):
                x=step(d,states[i],action)
                if i<n and x is None:break
                z.append(x)
            if len(z)!=len(disks):continue
            z=tuple(z)
            if z in seen or z in pending:continue
            pending.add(z)
            path=program+[action]
            if z[0][0]==goals[0][0] and all(visible(x,use_cwd)==y for x,y in zip(z,goals)):
                words=tuple(flattened(path))
                if words not in chosen:
                    chosen.add(words)
                    fits.append(dict(code=[a[2] for a in path],raw=list(words),at=work))
                    if len(fits)==k:return finish()
                continue
            pool.append((z,path,h[1:]+[idx],rank))
        # A value already equal to the requested one can still require a
        # state change. A collection may have the requested cardinality.
        def close(entry):
            state=entry[0];tag=state[0][0];dest=goals[0][0]
            if tag==dest:return all(v[1]==y[1] for v,y in zip(state,goals))
            if tag in ('PP','SS') and dest=='I':
                return all(len(v[1])==y[1] for v,y in zip(state,goals))
            return False
        pool.sort(key=close,reverse=True)
        # Reserve some beam positions per result type. A rare path or integer
        # should still get a chance when many candidate lists look similar.
        counts=Counter();queue=[];rest=[]
        for entry in pool:
            tag=entry[0][0][0]
            if counts[tag]<width//len(TYPES):
                counts[tag]+=1;queue.append(entry)
            else:rest.append(entry)
        queue+=rest[:width-len(queue)]
        seen.update(v[0] for v in queue)
        layers.append([work,len(queue),len(fits)])
    return finish()

LESSONS=('enter','listing','linefilter','linecount','allfiles','suffixfiles','ascend','localname')
def flip_symbol(word):
    return re.sub(r'(join|ends|prefix|contains)([01])',lambda m:m[1]+str(1-int(m[2])),word)
def add_bindings(defs,words):
    for body in (words,[flip_symbol(x) for x in words]):
        if body not in [w for n,w in defs]:defs.append(('f'+str(len(defs)),body))
def checkfit(lib,record,disks,goals):
    p=compile_words(lib,record['code'])
    return all(visible(execute(d,p),len(y)==3)==y for d,y in zip(disks,goals))

def curriculum(raw):
    defs=[];runs={}
    for j,name in enumerate(LESSONS):
        with tempfile.TemporaryDirectory() as tmp:
            ds=[lesson(Path(tmp)/str(i),name,i%8,84181+300*j+i) for i in range(12)]
            goals=[answer(d,name) for d in ds]
            # Unlabeled observations only for distinguishing otherwise
            # identical intermediate computations.
            run=solve(raw,ds[:5],goals[:5],ds[5:7],width=256,budget=26000,depth=8)
            choice=next((p for p in run['fits'] if checkfit(raw.lib,p,ds[7:],goals[7:])),None)
            if choice:add_bindings(defs,choice['raw'])
            runs[name]=dict(search=run,accepted=choice)
            print(name,run['attempts'],choice and choice['code'],flush=True)
    return defs,runs

if __name__=='__main__':
    assert not (OUT/'freeze.json').exists()
    p,training=train(library())
    np.savez(OUT/'raw.npz',*p)
    defs,runs=curriculum(Policy(library(),p))
    q,training2=train(library(defs))
    np.savez(OUT/'defined.npz',*q)
    write('lessons.json',dict(definitions=defs,tasks=runs,training=[training,training2]))
    print('definitions',defs,'training',training,training2)
