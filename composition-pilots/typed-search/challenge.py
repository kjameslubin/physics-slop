"""After the lock, replay fits on different directory and text patterns."""
from final_run import *
from functools import lru_cache

def extra_cases(root,kind,flip,known):
    rows=[]
    for i in range(12):
        r=root/str(i)
        d,p,x=make(r,634883,flip,kind,'test',i,False,known)
        if kind in ('tree','local'):
            for j in range(i%5):
                vm.emit(p/('M'+str(j)+x.upper()))
            if kind=='local' and i%3==0:
                (p/('X'+x.upper())).unlink()
            for j in range(i%4):
                vm.emit(p/('z '+str(j))/('Cap'+x.upper()))
            vm.emit(p/'a_1'/('z '+x))
            vm.emit(p/'z_2'/('a '+x))
            vm.emit(p/('space '+x+' end'))
            vm.emit(p/('lost'+x+'.old'))
            vm.emit(p/'no suffix')
            vm.emit(p/('folder new'+x)/'noise')
            (p/'empty').mkdir()
            for k in range(i%4):
                vm.emit(r/'zz-outside'/('noise'+str(k)+x))
            vm.emit(r/'zzz'/('zzzz'+x))
        else:
            lines=[' '+x+'  ',x,'',x+' xyx','other','Z'+x,'Z'+x,'L'+x.upper(),'last']
            lines=lines[i%7:]+lines[:i%7]
            vm.emit(p,'\n'.join(lines)+('\n' if i%2 else ''))
        rows.append((d,p,x))
    return rows

def stress(split,files):
    lib=build()[0];out=[]
    for kind in (['tree','notes'] if split=='known' else ['tree','notes','local','file']):
        for flip in (False,True):
            with tempfile.TemporaryDirectory() as tmp:
                tests=extra_cases(Path(tmp),kind,flip,split=='known')
                @lru_cache(None)
                def evaluate_code(raw):
                    p=vm.compile_words(lib,raw)
                    return [vm.visible(vm.execute(v[0],p),False) for v in tests]
                for path in files:
                    for row in load(path)['rows']:
                        if row['kind']!=kind or row['flip']!=flip:continue
                        truth=[reference(v,row['name']) for v in tests]
                        runs={}
                        for tag,r in row['runs'].items():
                            ok=[];failures=[]
                            for j,fit in enumerate(r['fits']):
                                pred=evaluate_code(tuple(fit['raw']))
                                if pred==truth:ok.append(j)
                                elif j in (0,r['winner']) and j in r['valid']:
                                    i=next(i for i in range(len(tests)) if pred[i]!=truth[i])
                                    failures.append(dict(j=j,code=fit['code'],example=i,expected=truth[i],
                                                    predicted=pred[i],n=sum(a==b for a,b in zip(truth,pred))))
                            runs[tag]=dict(passed=ok,failures=failures)
                        out.append(dict(seed=row['seed'],name=row['name'],flip=flip,runs=runs))
    return out

if __name__=='__main__':
    freeze()
    for s in ('new','known'):
        paths=[f'{s}-{i}.json' for i in SEEDS]
        if all((HERE/p).exists() for p in paths):
            rows=stress(s,paths)
            print(s,Counter((v['name'],tag) for v in rows for tag,r in v['runs'].items() if r['failures']))
            save(s+'-challenge.json',rows)
