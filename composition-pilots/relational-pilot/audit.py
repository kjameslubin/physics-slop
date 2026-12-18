"""Use SQLite to replay selected queries independently of the Boolean array evaluator."""
from followup import *
import sqlite3
from collections import Counter

def replay(rows,offset,metrics):
    for task in sorted({r['task'] for r in rows}):
        chosen=[r for r in rows if r['task']==task]
        queries=[emit(r) for r in chosen]
        trainrows=set()
        for i in range(8):
            w=make(task+offset,i,1)
            trainrows.add(w.last.tobytes())
        for i in range(16):
            w=make(task+offset,i,2)
            assert w.last.tobytes() not in trainrows
            db=connect(w)
            answers={q:[int(a[0]) for a in db.execute(q)] for q in set(queries)}
            X=table([w])
            for r,q in zip(chosen,queries):
                got=answers[q]
                want=np.flatnonzero(predict(X,r['chosen'],r['code']))
                assert np.array_equal(got,want)
                truth_ans=truth(w,r['policy']=='parity')
                ct=int(np.sum(truth_ans==predict(X,r['chosen'],r['code'])))
                r['replay_whole']=r.get('replay_whole',0)+int(ct==w.n)
                r['replay_hits']=r.get('replay_hits',0)+ct
                metrics['lists']+=1
            metrics['distinct_sql_executions']+=len(answers)
            db.close()

def matches(dataset,items):
    with (ROOT/dataset).open() as f:
        saved=list(csv.DictReader(f))
    assert len(saved)==len(items)
    for r in items:
        row=next(a for a in saved if (int(a['task']),a['mode'],a['policy'])==(r['task'],r['mode'],r['policy']))
        assert (int(row['whole']),int(row['parcel']))==(r['replay_whole'],r['replay_hits'])

def controls(metrics):
    rec=read('active-choices.json')
    for task in range(32):
        worlds=lab(task,0)
        for w in worlds:
            for f in product((0,1),repeat=2):
                assert np.array_equal(truth(w),[label(w,i,f) for i in range(w.n)])
        pool=lab(task,1)
        for r in rec:
            if r['task']!=task:continue
            for j,i,v,_ in r['trace']:
                assert label(pool[j],i,r['flags'])==v
                metrics['feedback_answers']+=1
            if r['mode']=='active':
                assert r['initial']==4 and [t[-1] for t in r['trace']]==[2,1]
                policyterms={('parcel',2),('last','recursive' if r['flags'][0] else 2,0,0),
                             ('last','recursive' if r['flags'][1] else 2,1,1)}
                assert {FIELDS[j] for j in r['chosen']}==policyterms
                metrics['exact_active_features']+=1
    change=read('change.json')
    db=sqlite3.connect(':memory:')
    db.executescript((ROOT/'sample.sql').read_text())
    q=(ROOT/'recall.sql').read_text()
    assert [a[0] for a in db.execute(q)]==change['after']
    db.execute('DELETE FROM history WHERE stamp=2')
    assert [a[0] for a in db.execute(q)]==change['before']
    assert set(change['after'])-set(change['before'])=={25,56,88}
    db.close()
    metrics['movement_replayed']=True

if __name__=='__main__':
    c=Counter()
    for prefix,shift in [('',0),('followup-',OFFSET)]:
        items=read(prefix+'choices.json')['items']
        replay(items,shift,c)
        matches(prefix+'scores.csv',items)
        print(prefix,'checked',flush=True)
    controls(c)
    (ROOT/'audit.json').write_text(json.dumps(dict(c),indent=2)+'\n')
    print(c)
