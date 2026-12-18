"""Probe programs on unused trees and change a single question for the sorted-name goal."""
from order import *
from collections import Counter
def challenge(row,text=False):
    _,target,ext=row
    if text:
        g.emit(target,'\n'.join(['plain','prefix'+ext+'suffix',ext.upper(),'  left'+ext,'trailing '+ext+' '+ext,'']))
        return
    g.emit(target/'aaa'/('zulu'+ext))
    g.emit(target/'zzz'/('alpha'+ext))
    g.emit(target/('.secret'+ext))
    g.emit(target/('temp'+ext+'.old'))
    g.emit(target/('Cap'+ext.upper()))
    (target/'empty').mkdir()
def check_new():
    book=json.loads((here/'fresh.json').read_text())
    pp=policies()
    out=[]
    for flip in (False,True):
        for text in (False,True):
            with tempfile.TemporaryDirectory() as tmp:
                root=Path(tmp)
                tests=[g.extra(root/str(i),904331,flip,'test',i,text) for i in range(24)]
                for case in tests:challenge(case,text)
                for row in book['rows']:
                    task=row['task']
                    if row['flip']!=flip or (task=='lines')!=text:continue
                    truth=[g.goal(v,task)[1] for v in tests]
                    for tag,r in row['runs'].items():
                        p=pp[tag.removesuffix('_10k')]
                        programs=[g.compile_words(p.lib,f['code']) for f in r['fits']]
                        y=[[g.output(v[0],prog) for v in tests] for prog in programs]
                        hits=[sum(a==b for a,b in zip(pred,truth)) for pred in y]
                        j=r['winner']
                        entry=dict(task=task,flip=flip,method=tag,correct_by_fit=hits,winner=j,
                              matches=hits[j] if j is not None else None,all24=j!=None and hits[j]==24,
                              ordinary=r['success'])
                        if task=='labels':
                            entry['example']={'goal':truth[0],'prediction':y[j][0]}
                            q=[g.extra(root/(tag+'q'+str(i)),book['demonstrations'],flip,'query',i,False) for i in range(16)]
                            # Same budget, add two files to the first candidate question.
                            _,folder,ext=q[0]
                            g.emit(folder/'aaa'/('zulu'+ext))
                            g.emit(folder/'zzz'/('alpha'+ext))
                            trial=dict(fits=[dict(code=f['code']) for f in r['fits']])
                            plans=g.planned(p,trial,[v[0] for v in q])
                            g.grade(trial,plans,[g.goal(v,task)[1] for v in q],[v[0] for v in tests],truth)
                            k=trial['winner']
                            entry['edited_query']=dict(index=trial['active'],winner=k,success=trial['success'],
                                 code=r['fits'][k]['code'] if k!=None else None,split=trial['split'])
                        out.append(entry)
    return out
def check_primary():
    totals=Counter()
    detail=[]
    pp=g.load_policy(True)
    for seed in g.SEEDS:
        for flip in (0,1):
            doc=g.read(f'trial-{seed}-{flip}.json')
            with tempfile.TemporaryDirectory() as tmp:
                tests,meta=g.make_bank(Path(tmp),seed,flip,'test',24)
                for d,info in zip(tests,meta):
                    target=d.root.joinpath(*d.start[:2])/info['source']
                    suffix=info['suffix']
                    assert not any(suffix in v.name and not v.name.endswith(suffix) for v in target.rglob('*') if v.is_file())
                    g.emit(target/('miss'+suffix+'.old'))
                truth=[g.truthful(d,flip)[1] for d in tests]
                assert truth==doc['verification']
                for cond,part in doc['experiments'].items():
                    for name in ('defined','defined_uniform'):
                        r=part['runs'][name]
                        failed=[]
                        for j in r['valid']:
                            f=r['fits'][j]
                            pred=[g.output(d,g.compile_words(pp.lib,f['code'])) for d in tests]
                            totals['passing_occurrences']+=1
                            if pred!=truth:
                                failed.append(dict(index=j,code=f['code'],mismatches=sum(x!=y for x,y in zip(pred,truth))))
                                totals['lost_occurrences']+=1
                        invalid={f['index'] for f in failed}
                        assert r['winner'] in r['valid'] and r['winner'] not in invalid
                        totals['winners_retained']+=1
                        detail.append(dict(seed=seed,flip=flip,condition=cond,method=name,failed=failed))
    return dict(counts=totals,detail=detail)
if __name__=='__main__':
    rows=check_new()
    for tag in sorted({r['method'] for r in rows}):
        for f in (False,True):
            rr=[r for r in rows if r['method']==tag and r['flip']==f]
            print(tag,f,[r['task'] for r in rr if r['all24']],[(r['matches'],r['edited_query']) for r in rr if r['task']=='labels'])
    primary=check_primary()
    print(primary['counts'])
    dump('challenge',dict(transfer=rows,primary=primary))
