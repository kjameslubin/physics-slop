"""Check validation decisions on additional, structurally varied cases without re-training."""
from prefix import *
def main():
    selection=t.load('selection.json')
    rows=selection['rows'];lib=t.build()[0]
    records=[]
    for kind in ('tree','notes','local','file'):
        for f in (False,True):
            with tempfile.TemporaryDirectory() as tmp:
                root=Path(tmp)
                samples=t.more(root,kind,f,False)
                for j,(d,path,ext) in enumerate(samples):
                    if kind=='tree':
                        # Unrelated files *inside* the project but outside the source path.
                        for i in range(1+j%3):vm.emit(d.root.joinpath(*d.start[:2])/'other'/('unused'+str(i)+'.dat'))
                for v in rows:
                    if v['kind']!=kind or v['flip']!=f:continue
                    task=v['name']
                    truth=[t.reference(z,task) for z in samples]
                    results={}
                    for k,r in v['runs'].items():
                        ok=False
                        if r['first']:
                            prog=vm.compile_words(lib,r['fits'][0]['code'])
                            pred=[vm.visible(vm.execute(z[0],prog),False) for z in samples]
                            ok=truth==pred
                        results[k]=dict(was=r['first'],now=ok,charge=r['charge'] if ok else LIMIT,
                                code=r['fits'][0]['code'] if r['fits'] else None)
                    records.append(dict(task=task,flip=f,runs=results))
    def count(tag):
        rr=[row['runs'][tag] for row in records]
        return [sum(v['now'] for v in rr),sum(v['charge'] for v in rr)]
    rounds=[]
    for r in selection['rounds']:
        old,new=r['control'],'+'.join(r['group'])
        a,b=count(old),count(new)
        accept=b[0]>=a[0] and b[1]<a[1]
        rounds.append(dict(candidate=new,control=old,before=a,after=b,accept=accept,original=r['accept']))
        if accept!=r['accept']:break
    print(rounds)
    for mode in ('base','f14+f15','f16+f17'):
        print(mode,[r['task'] for r in records if not r['flip'] and r['runs'][mode]['was'] and not r['runs'][mode]['now']])
    save('validation',dict(rounds=rounds,rows=records))
if __name__=='__main__':main()
