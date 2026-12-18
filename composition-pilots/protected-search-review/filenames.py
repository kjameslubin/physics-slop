"""Apply the saved OS programs to disposable trees with more varied names."""
from bind_test import OUT,save,load
from os_check import tree,seal,interact,plans,session,predict,reference
SUITE=('one copy','two copy','three copy','Mixed Report','mixed case',' Alpha def','Zulu import','  zulu example','beta example','Zebra file','zebras object')
def main():
    seal()
    original=load('os_results.json')
    rows=original['rows']
    names=['old','primitive','wide_primitive','wide_mixed','actions']
    report={}
    for group,extras in [('original',()),('previous',SUITE[:3]),('case',('Mixed Report',)),('varied',SUITE)]:
        losses={a:{} for a in names}
        states=0
        for k in range(1,5):
            requests=list(session(k))
            with tree(k) as (root,start):
                for folder in root.iterdir():
                    for f in extras:(folder/f).touch(exist_ok=False)
                for j,(prefix,code) in enumerate(plans()):
                    # Only listing commands can observe new, disjoint names.
                    if prefix[1]!='list':continue
                    r=rows[j]
                    raw,_=interact(root,start,requests,prefix,teacher=True)
                    guessed,_=interact(root,start,requests,r['inferred'])
                    for i,((s,x),(goal,ex)) in enumerate(zip(guessed,raw,strict=True)):
                        assert s==goal
                        states+=1
                        correct=b'' if goal[0] else reference(ex,code)
                        for arm in names:
                            prog=r['results'][arm]['program']
                            if any(r['results'][arm]['sessions']):continue
                            got=b'' if s[0] else predict(x,prog)
                            if got!=correct:
                                losses[arm].setdefault(j,dict(tree=k,request=i,query=code,program=prog,arguments=[a.decode() for a in x[1]],
                                  expected=correct.decode(),got=got.decode()))
        remains={a:original['stats'][a]['solved']-len(losses[a]) for a in names}
        report[group]=dict(extra=extras,checked=states,losses=losses,remaining=remains)
        print(group,remains,{a:list(losses[a]) for a in names},flush=True)
    assert not any(report['original']['losses'].values())
    for a in names:assert report['previous']['remaining'][a]==load('os_replay.json')['summary'][a]['remaining']
    save('filenames.json',report)
if __name__=='__main__':main()
