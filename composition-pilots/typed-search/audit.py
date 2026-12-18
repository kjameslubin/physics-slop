"""Post-training audit only. Compare all prefixes, including inside calls."""
from final_run import *
from functools import lru_cache
import reach

def trace_overlap():
    old=vm.load_policy(True).lib
    full=build()[0]
    words=Counter()
    prefixes=set()
    for code,count in load('practice.json'):
        seq=tuple(vm.flattened(vm.compile_words(old,code)))
        assert not {'closure(up)','resolve'}<=set(seq)
        words[seq]+=count
        prefixes.update(seq[:n] for n in range(1,len(seq)+1))
    exact=[(name,flip) for name in KNOWN for flip in (False,True) if
           tuple(vm.flattened(vm.compile_words(full,reach.program(name,flip)))) in prefixes]
    hits=[]
    for flip in (False,True):
        for kind in ('tree','notes','file','local'):
            for suite in ('known','new'):
                if suite=='known' and kind in ('file','local'):continue
                names=[t for t,k in (KNOWN if suite=='known' else NEW).items() if k==kind]
                with tempfile.TemporaryDirectory() as tmp:
                    rows=[make(Path(tmp)/str(i),208917,flip,kind,'test',i,i%2,suite=='known') for i in (0,3,6,11,15,22)]
                    goals={name:tuple(reference(row,name) for row in rows) for name in names}
                    ds=[row[0] for row in rows]
                    start=tuple(('P',d.start,d.start) for d in ds)
                    ops={(a[0],a[2]):a for v in old.values() for a in v if a[3]!='call'}
                    @lru_cache(None)
                    def pred(seq):
                        if not seq:return start
                        z=pred(seq[:-1])
                        if z is None:return None
                        a=ops[z[0][0],seq[-1]]
                        y=tuple(vm.step(d,x,a) for d,x in zip(ds,z))
                        return None if None in y else y
                    for seq in sorted(prefixes):
                        z=pred(seq)
                        if z is None:continue
                        obs=tuple(x[:2] for x in z)
                        for name,goal in goals.items():
                            if obs==goal:
                                hits.append(dict(task=name,flip=flip,seq=seq,terminal=words[seq],suite=suite))
                    pred.cache_clear()
    report=dict(walks=sum(words.values()),bodies=len(words),prefixes=len(prefixes),known_exact=exact,
                matches=hits)
    print('prefixes',len(prefixes),'exact',exact,'behavioral',Counter(v['task'] for v in hits))
    save('overlap.json',report)

def verify():
    check();freeze()
    # All typed calls must agree with raw execution including changes to wd.
    lib,extra=build()
    evidence=Counter()
    with tempfile.TemporaryDirectory() as tmp:
        for j,name in enumerate(('enter','ascend','linefilter','suffixfiles','localname','listing')):
            for i in range(6):
                d=vm.lesson(Path(tmp)/str(j*6+i),name,i,820462+i)
                if i%2:d.args=d.args[::-1]
                start=('P',d.start,d.start)
                # Construct input states of every required type by executing lessons.
                states={start}
                for n,prog in vm.read('lessons.json')['definitions']:
                    z=start
                    for a in vm.compile_words(lib,prog):
                        z=vm.step(d,z,a)
                        if z is None:break
                        states.add(z)
                for x in states:
                    for a in lib[x[0]]:
                        if a[2] not in ALL:continue
                        y=vm.step(d,x,a)
                        z=x
                        for b in a[4]:z=vm.step(d,z,b)
                        assert z==y
                        if y is not None:evidence[a[2]]+=1
    assert set(evidence)==set(ALL)
    save('call-checks.json',dict(sorted(evidence.items())))
    print('parity',sum(evidence.values()))
if __name__=='__main__':
    verify()
    trace_overlap()
