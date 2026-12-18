"""Post-lock replay only. Change case and lexical order on both sides."""
from experiment import *
from functools import lru_cache
def extra(root,i,flip):
    row=paired.make_case(root,29000819+i,flip,True)
    d,both,ext=row
    for j,p in enumerate(both.values()):
        for k in range((i+2*j)%6):
            vm.emit(p/('dir '+str(k))/('rEpEaT'+ext))
        vm.emit(p/('!First'+str(j)+ext))
        vm.emit(p/'~last'/('MiXeD Last'+str(i+j)+ext))
        vm.emit(p/('_infix'+ext+'z'))
        vm.emit(p/('t'+ext)/('a'+ext))
        (p/('B'+ext)).mkdir()
        if (i+j)%2:vm.emit(p/'~last'/('ZZZ'+ext.upper()))
        if (i+j)%3:vm.emit(p/'~last'/'~Top'/('Under_Score'+ext))
    vm.emit(root/'~~~outside'/('Wrong'+ext))
    return row
def replay(records):
    for flip in (False,True):
        with tempfile.TemporaryDirectory() as tmp:
            tests=[extra(Path(tmp)/str(i),i,flip) for i in range(24)]
            @lru_cache(None)
            def predicts(code):
                p=vm.compile_words(PAIR,code)
                return [vm.visible(vm.execute(x[0],p),False) for x in tests]
            @lru_cache(None)
            def gold(scope,name):return [reference(x,scope,name) for x in tests]
            for records_for_arm in records:
                for v in records_for_arm:
                    if v['flip']!=flip:continue
                    answers=gold(v['scope'],v['task'])
                    for r in v['runs'].values():
                        pred=predicts(tuple(r['raw'])) if r['raw'] else [None]*len(tests)
                        r['extra']=sum(x==y for x,y in zip(pred,answers))
                        r['frozen_ok']=r['ok']
                        if r['ok'] and pred!=answers:
                            i=next(i for i,x in enumerate(pred) if x!=answers[i])
                            r['failure']=dict(expected=answers[i],observed=pred[i])
                        r['ok']=r['ok'] and pred==answers
                        r['charge']=r['attempts'] if r['ok'] else CAP
            gold.cache_clear();predicts.cache_clear()

def main():
    lock()
    files=['heldout','cap','half']
    if (HERE/'initial.json').exists():files.append('initial')
    data={p:read(p+'.json')['rows'] for p in files}
    replay(list(data.values()))
    for v,u in zip(data['heldout'],data['cap']):
        for m in ('rule','learn'):
            assert all(u['runs'][m][k]==v['runs'][m][k] for k in ('attempts','code','costs','charge'))
    for name,rows in data.items():
        totals=summarize(rows)
        print(name,[(k,z['correct'],z['charge'],z['by10000']) for k,z in totals.items()])
        write(name+'-stress.json',dict(rows=rows,totals=totals))
if __name__=='__main__':main()
