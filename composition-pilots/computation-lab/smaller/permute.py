"""Exploratory sensitivity check. Learn again with the relevant columns in all possible positions."""
from search import ROOT,learn,Teacher,batch
from basis import Machine,CURSOR
from compare import load,stamp
from itertools import permutations
import gc,json

def translate(program,order):
    # Restore the original column names and erase cursor moves. No reordering.
    col=0;code=[]
    for op in program:
        if op=='next':col=(col+1)%len(order)
        elif op=='step':code.append('step'+str(order[col]))
        else:code.append(op)
    return tuple(code)

if __name__=='__main__':
    rows,pool=batch('fit',721)
    tutor=Teacher(rows)
    trials=[]
    for filepos,revisionpos in permutations(range(4),2):
        others=iter([0,3])
        order=[2 if k==filepos else 1 if k==revisionpos else next(others) for k in range(4)]
        moved=[tuple(r[i] for i in order) for r in rows]
        gc.collect()
        res=learn(moved,pool,tutor,False,CURSOR,20,False)
        code=translate(res['program'],order) if res['program'] else None
        if code:
            original=Machine(rows);shuffled=Machine(moved)
            assert all(original.run(code,q)==shuffled.run(res['program'],q)==tutor.run(q) for q in pool)
        trials.append(dict(order=order,file_position=filepos,commit_position=revisionpos,
                           code=code,steps=len(res['program']) if code else None,search=res))
        print(order,res['proposals'],code,flush=True)
    # Fully verify each distinct translated solution once.
    seen={}
    report=load(ROOT/'comparison.json')
    assert report['hashes']['sum']==stamp(ROOT/'sum.json')
    base=tuple(load(ROOT/'sum.json')['program'])
    seen[base]=report['exact']['sum']
    test,qs=batch('test',723)
    checker=Teacher(test);testmachine=Machine(test)
    for r in trials:
        code=r['code']
        if code is not None and code not in seen:
            seen[code]=sum(testmachine.run(code,q)==checker.run(q) for q in qs)
        r['exact']=seen.get(code)
    print('solved',sum(t['exact']==len(qs) for t in trials),'of',len(trials),flush=True)
    (ROOT/'positions.json').write_text(json.dumps(trials,indent=2)+'\n')
