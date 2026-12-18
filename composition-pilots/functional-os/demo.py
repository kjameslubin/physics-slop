"""Play the saved programs in a new fixture. No learning and no disk input from users."""
from trial import *
import argparse

def bounded(d,s,op,fuel):
    # The saved interpreter caps a closure at 256 values. In this standalone
    # runner only, make the cap adjustable at execution time.
    if s is None:return None
    if op[3]=='call':
        for child in op[4]:s=bounded(d,s,child,fuel)
        return s
    if op[3]!='closure':return step(d,s,op)
    t,value,wd=s
    name,kind=op[4]
    todo=[value];seen={value}
    for v in todo:
        if len(seen)>fuel:return None
        y=unary(name,v,d,wd)
        if y is None:continue
        for item in (y if kind==t+t else (y,)):
            if item in seen:continue
            if t=='P' and d.observe('kind',item)=='missing':continue
            todo.append(item);seen.add(item)
    return op[1],tuple(todo),wd

def runner(disk,p,fuel=4096):
    s=('P',disk.start,disk.start)
    rows=[]
    for op in p:
        s=bounded(disk,s,op,fuel)
        if s is None:rows.append([op[2],'no result']);break
        tag,x,cwd=s
        if tag=='P':v='/'.join(x)
        elif tag=='PP':v=f'{len(x)} paths'
        else:v=str(x)
        rows.append([op[2],v])
    return (s[1] if s else None),rows

def main():
    seal()
    parser=argparse.ArgumentParser()
    parser.add_argument('--limit',type=int,default=4096)
    args=parser.parse_args()
    pp=load_policy(True)
    doc=read('trial-82507-1.json')
    r=doc['experiments']['ambiguous']['runs']['defined']
    before,after=[compile_words(pp.lib,r['fits'][i]['code']) for i in (0,r['winner'])]
    with tempfile.TemporaryDirectory() as temp:
        root=Path(temp)
        d,meta=build(root/'query',82507,True,'query',r['active'])
        truth=truthful(d,True)[1]
        print('Start',meta['start'],'| Configuration',meta['marker'],'| Suffix',meta['suffix'])
        for label,p in [('Initial',before),('Survivor',after)]:
            result,trace=runner(d,p,args.limit)
            print(label,'→',' → '.join(f'{name} ({value})' for name,value in trace))
        print('Shell answer',truth)
        assert args.limit<256 or result==truth==13
        d,meta=build(root/'large',82507,True,'test',5)
        src=d.root.joinpath(*d.start[:2])/meta['source']
        for v in list(src.iterdir()):
            if v.is_dir():shutil.rmtree(v)
            else:v.unlink()
        for i in range(260):emit(src/(str(i)+meta['suffix']),'')
        truth=truthful(d,True)[1]
        original=output(d,after)
        result,trace=runner(d,after,args.limit)
        print('260-file case | Frozen interpreter',original,'| Runner',result,'| Shell',truth)
        if args.limit>=261:assert result==truth==260

if __name__=='__main__':
    import shutil
    main()
