"""Follow the path for the last-line problem through the beam and the visited set."""
from prefix import *
from copy import copy
def trace(demo,wit,mode):
    solver=copy(beam.policy(() if mode=='base' else t.GROUPS[0],'recent'))
    if mode in ('last','revisit'):
        solver.lib=solver.lib.copy()
        solver.lib['P']=solver.lib['P'][2:]+solver.lib['P'][:2]
    logs=[]
    globals_=vars(beam).copy()
    gold=vm.compile_words(solver.lib,['f10','f12','read','lines','last'])
    symbols=[tuple(vm.flattened(gold[:i])) for i in range(1,len(gold)+1)]
    def inspect_merge(path,seen,pending):
        raw=tuple(vm.flattened(path))
        if raw in symbols and (seen or pending):
            logs.append(dict(action='reject duplicate',code=[c[2] for c in path],seen=seen,pending=pending))
    def inspect_keep(level,pool,queue):
        for i,entry in enumerate(pool):
            raw=tuple(vm.flattened(entry[1]))
            if raw in symbols:
                logs.append(dict(action='queue' if entry in queue else 'prune',depth=level+1,
                   code=[c[2] for c in entry[1]],rank=i+1,total=len(pool),queue_size=len(queue)))
    globals_.update(inspect_merge=inspect_merge,inspect_keep=inspect_keep)
    body=source.replace('if z in seen or z in pending:continue',
            'inspect_merge(program+[action],z in seen,z in pending)\n            if z in seen or z in pending:continue')
    body=body.replace('        seen.update(v[0] for v in queue)','        inspect_keep(level,pool,queue)\n        seen.update(v[0] for v in queue)')
    if mode=='revisit':body=body.replace('seen.update(v[0] for v in queue)',"seen.update(v[0] for v in queue if not any(a[2] in ('f14','f15') for a in v[1]))")
    exec(body,globals_)
    disks=lambda rows:[v[0] for v in rows]
    r=globals_['solve'](solver,disks(demo),[t.reference(v,'last_line') for v in demo],disks(wit),192,24000,16,1,False,False)
    return dict(log=logs,attempts=r['attempts'],fits=r['fits'])
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as tmp:
        demo,wit,_,_=t.cases(Path(tmp),729379,False,'notes',False,24)
        doc={k:trace(demo,wit,k) for k in ('base','pair','last','revisit')}
    for tag,x in doc.items():print(tag,x)
    save('trace',doc)
