"""Retrospective control. A single fixed example after inspecting both errors."""
from samples import *
def one(v,root):
    ext='.md';name='start.cfg'
    base=root/'project';src=base/'cwd';dest=base/'dest'
    vm.emit(base/name,'dest\n')
    for p,hit in ((src,'MyFile'),(dest,'Report')):
        vm.emit(p/(hit+ext))
        vm.emit(p/'z.other')
    args=(ext,name) if v['flip'] else (name,ext)
    d=vm.Disk(root,args,src.relative_to(root).parts)
    case=(d,dict(current=src,config=dest),ext)
    trials=[vm.compile_words(PAIR,words) for words in v['q']['candidates']]
    pred=[vm.visible(vm.execute(d,p),False) for p in trials]
    answer=f.reference(case,v['scope'],v['task'])
    return next((i for i,z in enumerate(pred) if z==answer),None),d.cost['inner']
if __name__=='__main__':
    freeze()
    data=read('fresh.json')
    out=[]
    for suite in DRAWS:
        make=f.make if suite=='heldout' else f.confirm.varied
        for seed in DRAWS[suite]:
            for flip in (False,True):
                with tempfile.TemporaryDirectory() as tmp:
                    root=Path(tmp)
                    tests=[make(root/str(i),seed,flip,i) for i in range(8,56)]
                    tests.extend(f.stress.extra(root/('x'+str(i)),i,flip) for i in range(24))
                    for j,v in enumerate(data):
                        if v['seed']!=seed or v['flip']!=flip:continue
                        i,cost=one(v,root/('q'+str(j)))
                        code=v['q']['candidates'][i] if i is not None else None
                        if code:
                            p=vm.compile_words(PAIR,code)
                            ok=all(vm.visible(vm.execute(x[0],p),False)==f.reference(x,v['scope'],v['task']) for x in tests)
                        else:ok=False
                        out.append(dict(source_row=j,code=code,inner=cost,ok=ok,matched=ok if v['q']['choice']!=None else v['correct']))
    print('always',sum(x['ok'] for x in out),'matched',sum(x['matched'] for x in out),'inner',sum(x['inner'] for x in out))
    save('fixed.json',out)
