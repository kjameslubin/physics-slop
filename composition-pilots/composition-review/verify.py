"""Independent recounts from sibling artifacts. No training or changes to source data."""
from compare import D,ROOT,np,SEEDS,world
from pathlib import Path
from collections import defaultdict,Counter
from statistics import mean
import csv,json,hashlib
P=D.parent
def read(f):
    return list(csv.DictReader(f.open()))
def total(xs,k):
    return sum(int(x[k]) for x in xs)
def keys(p):
    return [2*'ABC'.index(t[0])+int(t[1]) for t in p.split()]

def bitop(x,u,k):
    # Apply a single operation with explicit bit indices and an eight-bit input.
    bits=[(x>>i)&1 for i in range(8)]
    if k==0:
        b=[np.where(u%2,bits[i-1],bits[(i+1)%8]) for i in range(8)]
    elif k in (1,3):
        if k==3:bits=bits[::-1]
        b=[(q+((u>>i)&1))%2 for i,q in enumerate(bits)]
    else:
        assert k==2
        b=[np.where((u>>(i-i%2))%2,bits[i^1],bits[i]) for i in range(8)]
    return sum(t<<i for i,t in enumerate(b))
# An exact lookup used only by this verifier, independent of the learned predictions.
v=np.arange(256)
exact=np.stack([bitop(v[None,:],v[:,None],k) for k in range(4)])
def oracle(p,X,paired=False):
    x,u,v=X.astype(np.int64)
    for t in p:
        c=(u,v)[t%2]
        if paired:
            a=exact[t//2,c>>8,x>>8]
            b=exact[t//2,c%256,x%256]
            x=4096*(a//16)+256*(b%16)+16*(b//16)+a%16
        else:
            x=exact[t//2,c,x]
    return x

report={}
t=read(P/'toy-model-compression-4bit/results/replication.csv')
assert len(t)==9
report['four_bit']={k:mean(float(r[k]) for r in t) for k in ['early_pct','late_pct','changed_pct']}
t=read(P/'toy-model-compression-training/results/scores.csv')
report['128_units']={k:total([r for r in t if r['method']==k and r['sample']=='third' and r['width']=='128'],'correct')/(3*262144) for k in ['pruned','same_data','same_macs']}
t=read(P/'warehouse-pilot/push.csv')
report['warehouse']={k:mean(int(x['solved']) for x in t if x['method']==k) for k in ['fixed','corners','learned','exact']}
t=read(P/'shared-references/confirmation.csv')
groups=defaultdict(list)
for x in t:
    if x['token']=='photo' and x['statement_type']=='familiar':
        groups[x['question_type'],x['board']].append(x)
assert all(len(v)==2 for v in groups.values())
report['photos']={q:{'boards':sum(k==q for k,i in groups),
   'keys':sum(all(r['retrieved_slots']==r['expected_slots'] for r in v) for (k,i),v in groups.items() if k==q),
   'both':sum(all(r['predicted_photo']==r['correct_photo'] for r in v) for (k,i),v in groups.items() if k==q)} for q in ['usual_question','new_question']}
F=P/'fork-pilot'
t=read(F/'programs.csv')
for r in t:
    cur=int(r['start'])
    for a,c,h in zip(r['operators'],map(int,r['controls'].split()),map(int,r['states_after_steps'].split())):
        cur=exact['ABCD'.index(a),c,cur]
        assert cur==h
    assert cur==int(r['target'])
costs=json.loads((F/'confirmation.json').read_text())
report['adding']={m:{q:sum(x[f'{m}_{s}']==x['target'] for x in t if x['suite']==q for s in SEEDS)
    for q in ('old','mixed')}|{'update_macs':mean(r['update_macs'] for r in costs[m])} for m in ['append','replay','rebuild']}
for m,r in report['adding'].items():
    for q in ('old','mixed'):assert r[q]==sum(x[q] for x in costs[m])
t=read(F/'scores.csv')
report['step12']={m:total([x for x in t if x['arm']==m],'step12') for m in ('shared','independent','map64','sensor','joint_sensor_180_120')}
C=P/'callable-pilot'
import sys
sys.path.insert(0,str(C))
from challenge import fresh
challenge=read(C/'challenge.csv')
base=Counter()
arms=Counter()
changes=0
for s in SEEDS:
    with np.load(C/f'predictions-{s}.npz') as w:
        for task,p in [('E',(0,5,2)),('F',(0,5,2,4,1,4,3))]:
            truth=oracle(p,w[task+'_inputs'].T)
            assert np.array_equal(w[task+'_truth'],truth)
            for key in w.files:
                if key.startswith(task+'_') and key.endswith('_64'):
                    base[key]+=int(np.count_nonzero(w[key]==truth))
        changes+=int(np.count_nonzero(w['F_nested_64']!=w['F_substitute_64']))
    with np.load(C/f'challenge-pred-{s}.npz') as w:
        for i,e,f,(a,b) in fresh(s):
            for r in (r for r in challenge if int(r['seed'])==s and int(r['case'])==i):
                arm=r['arm']
                true=oracle(e if arm=='E' else f,(a if arm=='E' else b)[64:].T)
                n=int(np.count_nonzero(w[f'{i}_{arm}']==true))
                assert n==int(r['correct'])
                arms[arm]+=n
            assert np.array_equal(w[f'{i}_nested'],w[f'{i}_repeat'])
report['calls']=dict(primary=base,changed=changes,challenge=arms,
  direct_F=total([r for r in read(C/'dense.csv') if r['source']=='F'],'test_correct'))
j=read(ROOT/'jit.csv')
report['students']=dict(fits=len(j),passed=total(j,'qualifies'),hits=total(j,'hits'),n=total(j,'n'))
report['stream']={}
for source,arms,shift in [('scores.csv',['meet','guided','fixed','random'],0),('fresh-scores.csv',['plain','mined','recent'],900000),('cold.csv',['cold'],900000)]:
    rows=read(ROOT/source)
    for m in arms:
        rs=[r for r in rows if r.get('arm','cold')==m]
        for s in SEEDS:
            preds=np.load(ROOT/f'pred-{m}-{s}.npz')['y']
            tasks=world.stream(s+shift)[0]
            for r in (r for r in rs if int(r['seed'])==s):
                i=int(r['i'])-1
                true=oracle(tasks[i][1],world.examples(s+shift,i,True),True)
                hits=int(np.count_nonzero(true==preds[i-(56 if m=='cold' else 0)]))
                assert hits==int(r['correct']) and int(hits>=.95*1024)==int(r['success'])
        report['stream'][m]=dict(n=len(rs),hits=total(rs,'correct'),passed=total(rs,'success'),steps=total(rs,'steps'))
for f in ['original','replica']:
    rows=read(D/(f+'-scores.csv'))
    if f=='original':
        for mode,arm in [('base','meet'),('guided','guided')]:
            selected=[x for x in rows if x['mode']==mode]
            src=[x for x in read(ROOT/'scores.csv') if x['arm']==arm]
            for a,b in zip(selected,src,strict=True):
                assert (a['model'],int(a['task'])+1,a['correct'],a['steps'])==(b['seed'],int(b['i']),b['correct'],b['steps'])
    results=[]
    for s in SEEDS:
        selected={m:[r for r in rows if int(r['model'])==s and r['mode']==m] for m in ('base','guided','join')}
        results.append(dict(seed=s,**{m:dict(passed=total(rs,'passed'),steps=total(rs,'steps'),seconds=sum(float(r['seconds']) for r in rs)) for m,rs in selected.items()}))
    report[f]=results
(D/'recount.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report,indent=1))
