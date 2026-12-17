"""Independent record simulator and dense forward pass for saved selections."""
import json,csv
from collections import Counter
from challenge import fresh
from tasks import SEEDS, draw
from learner import DIR,np
BASE=DIR.parent/'fork-pilot'

def simulate(words,batch):
    v=np.unpackbits(batch.astype('uint8')[:,:,None],axis=2,bitorder='little')
    x=v[:,0].copy()
    for w in words.split():
        if w=='id':
            continue
        u=v[:,int(w[1])+1]
        if w[0]=='A':
            x=np.where(u[:,:1],np.roll(x,1,axis=1),np.roll(x,-1,axis=1))
        elif w[0]=='B':
            x=np.bitwise_xor(x,u)
        else:
            assert w[0]=='C'
            pairs=x.reshape(-1,4,2)
            x=np.where(u[:,::2,None],pairs[:,:,::-1],pairs).reshape(-1,8)
    return np.packbits(x,axis=1,bitorder='little')[:,0]

def read(f):
    with (DIR/f).open() as s:
        return list(csv.DictReader(s))

def verify(seed):
    def only(f):
        return [a for a in read(f) if int(a['seed'])==seed]
    old=dict(np.load(BASE/f'weights-{seed}.npz'))
    models=dict(np.load(DIR/f'models-{seed}.npz'))
    matched=dict(np.load(DIR/f'dense-{seed}.npz'))
    saved=dict(np.load(DIR/f'predictions-{seed}.npz'))
    panel=dict(np.load(DIR/f'challenge-pred-{seed}.npz'))
    d=draw(seed)
    z=old['code_shared'].astype('d')
    all_rows=np.vstack(list(d.values()))
    assert len(np.unique(all_rows,axis=0))==len(all_rows)
    stats=Counter()
    changes=[]
    def forward(db,prefix,h):
        for j in (0,2,4):
            h=h.dot(db[prefix+'_'+str(j)])+db[prefix+'_'+str(j+1)]
            if j<4:
                h[h<0]=0.
        return h
    def closest(h):
        # Squared distances, double precision.
        return ((h*h).sum(1)[:,None]+(z*z).sum(1)[None,:]-2*h.dot(z.T)).argmin(1)
    def replay(words,rows,macro=None,student=False):
        h,u,v=(z[q] for q in rows.T)
        for w in words.split():
            if w=='id':
                continue
            j=int(w[1])
            a,b=(u,v) if j==0 else (v,u)
            if w[0]=='E' and student:
                h=forward(models,'student',np.c_[h,a,b])
            else:
                for step in (macro.split() if w[0]=='E' else [w[0]+'0']):
                    h=forward(old,'shared'+str('ABC'.index(step[0])),np.c_[h,(a,b)[int(step[1])]])
        return closest(h)
    truth={'E':'A0 C1 B0','F':'A0 C1 B0 C0 A1 C0 B1','G':'A1 B0 C0 A0 C1 B1 C0'}
    cache={}
    points=only('scores.csv')
    for t in 'EFG':
        assert np.array_equal(saved[t+'_inputs'],d[t+'test'])
        assert np.array_equal(saved[t+'_truth'],simulate(truth[t],d[t+'test']))
        stats['primary_targets']+=len(saved[t+'_truth'])
    for a in points:
        t,m,arm=a['task'],a['m'],a['arm']
        q=d[t+'test']
        p=a['program']
        key=(t,p,arm in ('student_search','student_first','substitute'))
        if p=='dense':
            net='student' if arm=='student' else t+m
            guess=closest(forward(models,net,z[q].reshape(len(q),48)))
        else:
            if key not in cache:
                cache[key]=replay(p,q,truth['E'],key[-1])
            guess=cache[key]
        pred=saved['_'.join((t,arm,m))]
        different=int(np.sum(guess!=pred))
        stats['changed_double_precision']+=different
        for k in np.flatnonzero(guess!=pred):
            changes.append(dict(seed=seed,task=t,arm=arm,m=m,index=int(k),saved=int(pred[k]),double=int(guess[k]),target=int(saved[t+'_truth'][k])))
        assert int(a['test_correct'])==int((pred==saved[t+'_truth']).sum())
        n=int(a['raw_calls'])*13824+int(a['student_calls'])*15360+int(a['training_macs'])
        assert n==int(a['incremental'])
        stats['primary_predictions']+=len(q)
        stats['primary_arms']+=1
    for a in only('dense.csv'):
        if a['source']=='teacher':
            continue
        t=a['source']
        q=d[t+'test']
        guess=closest(forward(matched,t,z[q].reshape(len(q),48)))
        assert abs(int((guess==saved[t+'_truth']).sum())-int(a['test_correct']))<=2
        stats['extra_dense_predictions']+=len(q)
    for i,e,f,(a,b) in fresh(seed):
        records=[k for k in only('challenge.csv') if int(k['case'])==i]
        assert len(records)==5
        macro=next(k['program'] for k in records if k['arm']=='E')
        for k in records:
            arm=k['arm']
            q=(a if arm=='E' else b)[64:]
            correct=simulate(k['truth'],q)
            guess=replay(k['program'],q,macro)
            recorded=panel[f'{i}_{arm}']
            diff=int(np.sum(guess!=recorded))
            for j in np.flatnonzero(guess!=recorded):
                changes.append(dict(seed=seed,case=i,arm=arm,index=int(j),saved=int(recorded[j]),double=int(guess[j]),target=int(correct[j])))
            stats['changed_double_precision']+=diff
            assert int(np.sum(correct==recorded))==int(k['correct'])
            stats['challenge_predictions']+=len(recorded)
            stats['challenge_arms']+=1
        stats['nested_repeat_disagree']+=int(np.sum(panel[f'{i}_nested']!=panel[f'{i}_repeat']))
        stats['nested_table_disagree']+=int(np.sum(panel[f'{i}_nested']!=panel[f'{i}_table']))
    stats['nested_distilled_disagree']+=int(np.sum(saved['F_nested_64']!=saved['F_substitute_64']))
    stats['nested_raw_disagree']+=int(np.sum(saved['F_nested_64']!=saved['F_raw_64']))
    stats['wrong_argument_hits']+=int(np.sum(replay('E0 C0 E0',d['Ftest'],truth['E'])==saved['F_truth']))
    stats['omit_second_hits']+=int(np.sum(replay('E0 C0',d['Ftest'],truth['E'])==saved['F_truth']))
    stats['wrong_argument_n']+=len(d['Ftest'])
    return stats,changes

if __name__=='__main__':
    totals=Counter()
    changes=[]
    for s in SEEDS:
        stat,delta=verify(s)
        totals.update(stat)
        changes.extend(delta)
    print(changes[:5])
    assert len(changes)==totals['changed_double_precision'] and len(changes)<=5
    print(totals)
    (DIR/'audit.json').write_text(json.dumps(dict(totals,changes=changes),indent=2)+'\n')
