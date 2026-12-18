"""Replay old predictions after inspecting omitted lowercasing. No new search."""
from challenge import *

def more(root,kind,flip,known):
    rows=extra_cases(root,kind,flip,known)
    for i,(d,p,x) in enumerate(rows):
        if kind in ('tree','local'):
            vm.emit(p/('MiXeD'+x))
            vm.emit(p/('_mark'+x))
            vm.emit(p/'low'/('Name With Space'+x))
            vm.emit(p/('Pre'+x+'POst'))
            vm.emit(p/('s'+str(i))/('MiXeD'+x))
            vm.emit(p/('x'+str(i))/('INNER'+x.upper()))
            vm.emit(p/'?dir'/('Cap'+x))
            if kind=='local':
                vm.emit(d.root/'zzzz'/('zzz'+x))
        else:
            vm.emit(p,'head\n'+p.read_text()+'\n_'+x+'\nMiXeD\n')
    return rows

def main():
    freeze()
    lib=build()[0]
    early=load('early.json')
    for split in ('known','new'):
        rows=sum([load(f'{split}-{s}.json')['rows'] for s in SEEDS],[])
        prev={(v['seed'],v['flip'],v['name']):v for v in load(split+'-challenge.json')}
        for flip in (False,True):
            for kind in (['tree','notes'] if split=='known' else ['tree','notes','local','file']):
                with tempfile.TemporaryDirectory() as tmp:
                    tests=more(Path(tmp),kind,flip,split=='known')
                    @lru_cache(None)
                    def pred(words):
                        p=vm.compile_words(lib,words)
                        return [vm.visible(vm.execute(v[0],p),False) for v in tests]
                    for v in rows:
                        if v['flip']!=flip or v['kind']!=kind:continue
                        truth=[reference(x,v['name']) for x in tests]
                        orig=prev[v['seed'],flip,v['name']]['runs']
                        er=next((x['runs'] for x in early if x['name']==v['name'] and x['flip']==flip and x['seed']==v['seed']),{})
                        for t,r in v['runs'].items():
                            fits=r['fits']
                            prog=[pred(tuple(f['raw'])) for f in fits]
                            valid=[i for i in r['valid'] if i in orig[t]['passed'] and prog[i]==truth]
                            r['strict_valid']=valid
                            r['strict_first']=0 in valid
                            r['strict_success']=r['winner'] in valid
                            r['strict_charge']=fits[0]['at'] if 0 in valid else BUDGET
                            if t in er:
                                assert er[t]['first']==(r['first'] and 0 in orig[t]['passed'])
                                er[t]['strict']=r['strict_first']
                            if r['first'] and not r['strict_first']:
                                r['old_error']=orig[t]['failures']
                                if prog[0]!=truth:
                                    j=next(i for i,x in enumerate(prog[0]) if x!=truth[i])
                                    r['mixed_error']=dict(index=j,correct=truth[j],predicted=prog[0][j])
                        if er:
                            r=er['recent_base']
                            r['strict']=r['first'] and pred(tuple(r['fits'][0]['raw']))==truth
                    pred.cache_clear()
        save('strict-'+split+'.json',rows)
    for v in early:
        for r in v['runs'].values():
            r['strict_charge']=r['charge'] if r['strict'] else BUDGET
    save('strict-early.json',early)
if __name__=='__main__':main()
