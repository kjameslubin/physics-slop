from episodes import MODULES, episode, references
from machine import Shell,VM,demonstrate

def demonstrations():
    traces=[]
    meta=[]
    for i in range(len(MODULES['train'])):
        with episode('train',i) as (root,cmds,info):
            meta.append(info)
            sh=Shell(root,root,root)
            for q,r in zip(cmds,references(root,cmds),strict=True):
                m=VM(sh,q)
                trace=[]
                while m.code is None:
                    action=demonstrate(q.goal,m.event)
                    trace.append((m.event,action))
                    m.step(action)
                m.cleanup()
                if m.result()!=r:raise ValueError((i,q,'demonstration mismatch'))
                traces.append((q.goal,trace))
    return traces,meta
