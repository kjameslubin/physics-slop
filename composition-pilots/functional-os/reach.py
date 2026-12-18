"""Post-hoc hand solutions for the extra tasks. These do not enter training."""
from grow import *
import sys, linecache

def program(task,flip):
    start=['f15' if flip else 'f14']
    end='0' if flip else '1'
    files='f9' if flip else 'f8'
    return start+{
        'all':['f7','count'],
        'direct':['entries','filter(file)','filter(base ends'+end+')','count'],
        'dirs':['closure(entries)','filter(dir)','count','minus1'],
        'labels':[files,'map(base)','unique','sort'],
        'distinct':[files,'map(base)','unique','count'],
        'casefold':['f7','map(base)','map(lower)','filter(ends'+end+')','count'],
        'basename':['base'],
        'lines':['read','lines','filter(contains'+end+')','count']
    }[task]

def diagnose(pp,ds,goals,witness,correct):
    disks=ds+witness
    x=tuple(('P',d.start,d.start) for d in disks)
    targets={}
    for i,a in enumerate(correct):
        x=tuple(step(d,s,a) for d,s in zip(disks,x))
        targets[x]=i+1
    decisions=[]
    def watch(frame,event,arg):
        if frame.f_code is not solve.__code__:return None
        if event=='line' and 'seen.update(v[0]' in linecache.getline(frame.f_code.co_filename,frame.f_lineno):
            scope=frame.f_locals
            kept=set(x[0] for x in scope['queue'])
            for rank,entry in enumerate(scope['pool'],1):
                if entry[0] in targets:
                    decisions.append(dict(step=targets[entry[0]],depth=scope['level']+1,
                        via=[v[2] for v in entry[1]],order=rank,total=len(scope['pool']),kept=entry[0] in kept))
        return watch
    before=sys.gettrace()
    try:
        sys.settrace(watch)
        run=solve(pp,ds,goals,witness,192,24000,16,12,False)
    finally:sys.settrace(before)
    return decisions,run

def main():
    seal()
    pp=Policy(library(extended()),None)
    results=[]
    for flip in (False,True):
        for text in (False,True):
            with tempfile.TemporaryDirectory() as tmp:
                root=Path(tmp)
                source=fixture(root,32113,flip,text)
                tests=[extra(root/str(i),117239,flip,'test',i,text) for i in range(24)]
                for task in TASKS:
                    if (task=='lines')!=text:continue
                    p=compile_words(pp.lib,program(task,flip))
                    allcases=source['ordinary']+source['test']+tests
                    assert all(visible(execute(t[0],p),False)==goal(t,task) for t in allcases)
                    case=dict(flip=flip,name=task,code=program(task,flip),cases=len(allcases))
                    if task=='distinct' and not flip:
                        trace,r=diagnose(pp,[a[0] for a in source['ordinary']],
                              [goal(t,task) for t in source['ordinary']],[t[0] for t in source['witness']],p)
                        example=next(t['expanded'] for t in read('growth.json')['rows'] if t['task']==task and not t['flip'])
                        assert r['attempts']==example['attempts'] and r['layers']==example['layers']
                        case['trace']=trace
                        print(trace)
                    results.append(case)
    write('reach.json',results)
    print('verified hand programs',len(results))
if __name__=='__main__':main()
