"""A wider input, longer practice and mass-preserving head expansion."""
from common import *
import random,tempfile
from math import log

def feature(ds,states,goals):
    old=vm.feature(states,goals)
    ex=[0.]*12
    for d,(t,v,wd),g in zip(ds,states,goals):
        strings= v if t=='SS' else (v,) if t=='S' else tuple(p[-1] for p in v if p) if t=='PP' else v[-1:] if t=='P' else ()
        m=max(len(strings),1)
        ex[0]+=len(set(strings))/m
        ex[1]+=len(set(x.lower() for x in strings))/m
        ex[2]+=sum(x.lower()!=x for x in strings)/m
        ex[3]+=wd!=d.start
        for j,a in enumerate(d.args):
            ex[4+j]+=sum(a in x for x in strings)/m
            ex[6+j]+=sum(x.endswith(a) for x in strings)/m
            ex[8+j]+=float(a.startswith('.'))
            ex[10+j]+=sum(a.lower() in x.lower() for x in strings)/m
    return old+[x/len(states) for x in ex]

class Guide(vm.Policy):
    def ranks(self,states,goals):
        x=np.asarray([feature(self.ds,s[:len(goals)],goals) for s,h in states],dtype='f')
        return vm.forward(x,np.asarray([h for s,h in states]),self.net)[0]

def practice(lib):
    rand=random.Random(436870)
    ids={key:i for i,key in enumerate(vm.vocab(lib))}
    rows=[];counts=Counter();codes=Counter()
    # No complete cross-project composition in teacher trajectories.
    bits={a: set(vm.flattened([a])) & {'closure(up)','resolve'} for ops in lib.values() for a in ops}
    with tempfile.TemporaryDirectory() as tmp:
        for j,name in enumerate(('enter','ascend','linefilter','suffixfiles','localname','listing')):
            ds=[vm.lesson(Path(tmp)/str(j*3+i),name,i+1,623190+j*3+i) for i in range(3)]
            start=tuple(('P',d.start,d.start) for d in ds)
            for trial in range(1300):
                for d in ds:
                    if trial:d.args=d.args[::-1]
                x=start;seen={x};h=[len(ids)]*4;trail=[];used=set()
                for _ in range(rand.randrange(1,9)):
                    ops=lib[x[0][0]].copy()
                    rand.shuffle(ops)
                    for op in ops[:14]:
                        if len(used|bits[op])==2:
                            counts['barred_edges']+=1
                            continue
                        z=tuple(vm.step(d,s,op) for d,s in zip(ds,x))
                        if None in z or z in seen:continue
                        idx=ids[op[0],op[2]]
                        trail.append((x,h,idx,op))
                        h=h[1:]+[idx];x=z;seen.add(x);used.update(bits[op])
                        break
                    else:break
                if not trail:continue
                goals=[vm.visible(s,x[0][0]=='P') for s in x]
                rows.extend((feature(ds,s,goals),hist,idx) for s,hist,idx,op in trail)
                code=tuple(op for _,_,_,op in trail)
                codes[tuple(op[2] for op in code)]+=1
                counts['walks']+=1
                counts['multiple_calls']+=sum(a[3]=='call' for a in code)>=2
                counts['changed_wd_integer']+=x[0][0]=='I' and any(s[2]!=d.start for s,d in zip(x,ds))
                counts['depth_eight']+=len(trail)==8
    save('practice.json',[[k,v] for k,v in sorted(codes.items())])
    return tuple(np.asarray(x,dtype='f' if i==0 else int) for i,x in enumerate(zip(*rows))),counts

def split(net,old,new,extra,rows):
    w,b,e,pos,proj,c=net
    ids={key:i for i,key in enumerate(vm.vocab(old))}
    parent={(a['src'],a['name']):(a['src'],a['body'][0]) for a in extra}
    mapping=np.array([ids[parent.get(k,k)] for k in vm.vocab(new)])
    size=np.bincount(mapping)
    bigger=[w,b,e[np.r_[mapping,len(ids)]],pos,proj[:,mapping],c[mapping]-np.log(size[mapping]).astype('f')]
    x,h,_=rows
    lookup=np.array([vm.vocab(new).index(k) for k in ids]+[len(mapping)])
    p=vm.soft(vm.forward(x[:1024],h[:1024],net)[0])
    q=vm.soft(vm.forward(x[:1024],lookup[h[:1024]],bigger)[0])
    delta=float(np.max(np.abs(p-q@np.eye(len(ids))[mapping])))
    assert delta<1.e-5
    return bigger,delta

def main():
    check();old=vm.load_policy(True).lib
    new,extra=build()
    t=vm.ms()
    rows,counts=practice(old)
    gen=vm.ms()-t
    # Keep the original architecture, optimizer and number of updates.
    import guide
    orig=guide.dataset
    try:
        guide.dataset=lambda lib:rows
        net,logbook=guide.train(old)
    finally:guide.dataset=orig
    t=vm.ms()
    larger,delta=split(net,old,new,extra,rows)
    ledger=dict(sample_ms=gen,train=logbook,counts=counts,split_ms=vm.ms()-t,
                split_error=delta,expanded_weights=sum(x.size for x in larger),calls=extra)
    np.savez(HERE/'policy.npz',*net)
    save('training.json',ledger)
    print(ledger)
if __name__=='__main__':main()
