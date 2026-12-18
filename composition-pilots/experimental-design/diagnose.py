from edits import *
def run_partial():
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp);source=root/'source';source.mkdir()
        ps,log,ds,y,rows=partial(source)
        rivals,n=ask.rivals(log['programs'][0],ds[:6],y[:6])
        # None of the following decisions see the source location or test outcomes.
        decisions={}
        for mode in ('active','random','syntax'):
            probe,pred,stats=plan(root/mode,ds[0],ps,5146419,mode)
            decisions[mode]=(probe,pred,stats)
        choices={}
        for mode,(probe,pred,stats) in decisions.items():
            # Reference sees the generated tree only after the query is fixed.
            p=rows[0][1][4].relative_to(ds[0].root)
            suffix=rows[0][2]
            gold=next(v.name.lower() for v in sorted((probe.root/p).rglob('*')) if v.is_file() and v.name.endswith(suffix))
            j=select(pred,('S',gold))
            choices[mode]=dict(stats=stats,predictions=pred,answer=gold,index=j)
        def matches(p):return sum(predict(d,p)==g for d,g in zip(ds[8:],y[8:]))
        hits=list(map(matches,ps))
        rhits=list(map(matches,rivals))
        for u in choices.values():u['checks']=hits[u['index']] if u['index']!=None else 0
        out=dict(beam=log,hits=hits,one_edit=dict(tested=n,hits=rhits),choices=choices)
        dump('two-edit.json',out)
        print('beam',hits,'one-edit',max(rhits))
        for tag,v in choices.items():print(tag,v['index'],v['checks'],v['stats']['actions'],v['predictions'][0],v['answer'])
if __name__=='__main__':run_partial()
