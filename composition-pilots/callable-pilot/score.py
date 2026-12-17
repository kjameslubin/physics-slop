"""Evaluate the locked choices and export per-query predictions."""
import csv,json
from learner import DIR,Library,Cost,expand,name,model,np,RAW,DENSE
from tasks import draw,target,encode,SEEDS,TEST,BUDGETS
from learn import BASE
from collections import defaultdict

def writecsv(file,rows):
    with (DIR/file).open('w',newline='') as f:
        w=csv.DictWriter(f,fieldnames=rows[0])
        w.writeheader()
        w.writerows(rows)

def score(seed):
    inp=draw(seed)
    weights=dict(np.load(BASE/f'weights-{seed}.npz'))
    fitted=dict(np.load(DIR/f'models-{seed}.npz'))
    choices=json.loads((DIR/f'choices-{seed}.json').read_text())
    base=json.loads((BASE/f'cost-{seed}.json').read_text())
    foundation=sum(base[key]['training_macs'] for key in ['parent','shared0','shared1','shared2'])
    info={(p['task'],p['arm'],p['m']):p for p in choices}
    rows=[]
    pred={}
    def net(key):
        return [fitted[f'{key}_{k}'] for k in range(6)]
    for p in choices:
        t,arm,m=p['task'],p['arm'],p['m']
        distilled=arm in ['student_first','substitute','student_search']
        lib=Library(weights,p.get('macro',()),net('student') if distilled else None)
        def evaluate(rows):
            X=encode(lib,rows)
            bill=Cost()
            if arm in ['student','flat']:
                h=model(net('student' if arm=='student' else f'{t}{m}'),np.hstack(X))
                bill.student_calls+=len(h)
            else:
                h=lib.run(p['program'],X,bill)
            return lib.decode(h,bill),bill
        train,_=evaluate(inp[t][:m])
        train_hits=int(np.sum(train==target(t,inp[t][:m])))
        if 'train_hits' in p:
            assert train_hits==p['train_hits'], (seed,t,m,arm,train_hits,p['train_hits'])
        query=inp[t+'test']
        truth=target(t,query)
        y,bill=evaluate(query)
        pred[f'{t}_{arm}_{m}']=y.astype(np.uint8)
        pred[t+'_inputs']=query.astype(np.uint8)
        pred[t+'_truth']=truth.astype(np.uint8)
        n=int(np.sum(y==truth))
        cost=p['cost']
        extra=0
        if arm.startswith('nested') or arm.startswith('student') or arm=='substitute':
            extra+=info['E','raw',m]['cost']['macs']
        if distilled:
            extra+=info['E','student',64]['cost']['macs']
        if arm=='substitute':
            extra+=info['F','nested',64]['cost']['macs']
        init=0 if arm=='flat' else foundation
        rows.append(dict(seed=seed,task=t,m=m,arm=arm,program=p.get('text','dense'),
            train_correct=train_hits,test_correct=n,test_n=TEST,accuracy=n/TEST,
            fallback=int(p.get('fallback',False)),candidates=cost['candidates'],
            raw_calls=cost['calls'],student_calls=cost['student_calls'],
            training_macs=cost['train_macs'],incremental=cost['macs'],decode=cost['decode_macs'],
            with_e=extra+cost['macs'],with_library=init+extra+cost['macs'],
            seconds=cost['seconds'],inference=bill.fields()['macs']//TEST))
    np.savez_compressed(DIR/f'predictions-{seed}.npz',**pred)
    return rows

def aggregate(rows):
    groups=defaultdict(list)
    for r in rows:
        groups[r['task'],r['arm'],r['m']].append(r)
    for (t,arm,m),items in sorted(groups.items()):
        assert len(items)==len(SEEDS) or arm=="nested_first"
        def mean(k):
            return sum(r[k] for r in items)/len(items)
        yield dict(task=t,arm=arm,m=m,hits=sum(r['test_correct'] for r in items),
                   seeds=len(items),total=TEST*len(items),accuracy=mean('accuracy'),
                   minimum=min(r['accuracy'] for r in items),train=mean('train_correct')/m,
                   passes=sum(r['accuracy']>=.95 for r in items),fallbacks=sum(r['fallback'] for r in items),
                   gmac=mean('incremental')/1e9,decode_gmac=mean('decode')/1e9,
                   with_e=mean('with_e')/1e9,all_gmac=mean('with_library')/1e9,
                   milliseconds=mean('seconds')*1000,inference=mean('inference'))

if __name__=='__main__':
    rows=[r for s in SEEDS for r in score(s)]
    writecsv('scores.csv',rows)
    summary=list(aggregate(rows))
    writecsv('summary.csv',summary)
    for r in summary:
        if r['m']==64 or r['arm'] in ('nested','repeat','raw','flat') and r['task']!='G':
            print('{task} {m:4} {arm:14} {hits:5} {accuracy:7.3%} {train:7.3%} {passes} {fallbacks} {gmac:9.5f} {with_e:9.5f} {milliseconds:7.2f}'.format(**r))
