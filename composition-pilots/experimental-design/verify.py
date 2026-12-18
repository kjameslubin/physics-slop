"""Post-lock stress replay. No new program searches or adjustments."""
from confirm_edits import *
import csv
from functools import lru_cache
def varied(root,i,flip):
    rng=random.Random(31500981+i)
    suffix=rng.choice(['.rs','.cpp','.ts'])
    base=root/'r'
    marker='which dir.txt'
    dirs=dict(current=base/'a'/'b'/'here',config=base/'data'/'somewhere')
    vm.emit(base/marker,'data/somewhere\n')
    vm.emit(root/marker,'unrelated\n')
    for j,home in enumerate(dirs.values()):
        vm.emit(home/'a group'/(' same'+suffix))
        vm.emit(home/'b group'/(' same'+suffix))
        vm.emit(home/('folder'+suffix)/('MiX'+suffix.upper()))
        vm.emit(home/('ends'+suffix+'.bak'))
        for k in range(rng.randrange(0,9)):
            path=home.joinpath(*[str(rng.randrange(4)) for _ in range(rng.randrange(5))])
            vm.emit(path/('File'+str(k)+rng.choice([suffix,'.old'])))
        (home/'unused').mkdir()
        vm.emit(home/'~fin'/(' LAST'+str(i+j)+(suffix if i%2 else '.other ')))
    args=(marker,suffix)
    return vm.Disk(root,args[::-1] if flip else args,dirs['current'].relative_to(root).parts),dirs,suffix
def verify():
    lock()
    log=[]
    for flip in (False,True):
        with tempfile.TemporaryDirectory() as tmp:
            test=[varied(Path(tmp)/str(i),i,flip) for i in range(24)]
            @lru_cache(None)
            def preds(code):
                p=vm.compile_words(PAIR,code)
                return [predict(d,p) for d,_,_ in test]
            @lru_cache(None)
            def refs(s,k):return [target(t,s,k) for t in test]
            for tag in TASKS:
                data=read('fresh-'+tag+'.json')
                assert summarize(data['rows'])==data['totals']
                for v in data['rows']:
                    if v['flip']!=flip:continue
                    for method,entry in v['arms'].items():
                        s=v['scope']
                        if method!='initial':
                            assert entry['choices']=={k:select(entry['pred'],g) for k,g in entry['answers'].items()}
                        for k,j in entry['choices'].items():
                            prog=v['search']['programs'][j] if j!=None else []
                            ok=j in v['valid'][k]
                            assert ok==(k in entry['passed'])
                            hits=sum(a==b for a,b in zip(preds(tuple(prog)),refs(s,k))) if prog else 0
                            log.append([tag,v['seed'],int(flip),s,method,k,' '.join(prog),ok,hits])
            refs.cache_clear();preds.cache_clear()
    assert len(log)==1040
    with (HERE/'answers.csv').open('w',newline='') as fp:
        w=csv.writer(fp);w.writerow('family seed flip scope method task code pass_original24 extra_hits24'.split());w.writerows(log)
    print('Passing both sets',Counter(v[4] for v in log if v[-1]==24 and v[-2]))
    print('Previously valid failures',Counter(v[4] for v in log if v[-1]!=24 and v[-2]))
    print('Distinct programs',len({v[6] for v in log if v[4]=='typed'}))
if __name__=='__main__':verify()
