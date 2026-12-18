"""Exploratory post-lock question. Retain all saved candidates and their order."""
from final_run import *
def replay(split):
    lib=build()[0]
    results=[]
    for v in load('strict-'+split+'.json'):
        with tempfile.TemporaryDirectory() as tmp:
            row=make(Path(tmp)/'probe',v['seed']+709, v['flip'],v['kind'],'query',5,False,split=='known')
            d,p,x=row
            if p.is_dir():
                for name in ['CamelCase'+x,'dup'+x.upper(),'another'+x.upper(),'unrelated','aa/Zebra'+x,'zz/alpha'+x]:
                    vm.emit(p/name)
                vm.emit(d.root/'zz-outside'/('wrong'+x))
            else:
                vm.emit(p,'Pair '+x+'\n'+x.upper()+'\nx'+x+'x\nPair '+x+'\n end ')
            predictions={}
            for t,r in v['runs'].items():
                d.cache.clear();d.cost.clear()
                preds=[vm.visible(vm.execute(d,vm.compile_words(lib,f['raw'])),False) for f in r['fits']]
                predictions[t]=dict(predictions=preds,inner=d.cost['inner'])
            y=reference(row,v['name'])
            for t,a in predictions.items():
                r=v['runs'][t]
                j=next((j for j,z in enumerate(a['predictions']) if z==y),None)
                a.update(index=j,valid=j in r['strict_valid'],previous=r['strict_success'])
            results.append(dict(name=v['name'],seed=v['seed'],flip=v['flip'],answer=y,runs=predictions))
    save('question-'+split+'.json',results)
    for t in results[0]['runs']:
        cases=[v['runs'][t] for v in results]
        print(split,t,sum(x['previous'] for x in cases),sum(x['valid'] for x in cases),
              sum(x['previous'] and not x['valid'] for x in cases),sum(x['inner'] for x in cases))
if __name__=='__main__':
    freeze()
    replay('new');replay('known')
