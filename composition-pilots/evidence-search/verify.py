"""Check accounting, lock integrity and fit reconstruction. Export concise rows."""
from eval8 import *
import csv
import fresh, fit
def check():
    lock()
    fresh.freeze()
    model=read('model.json')
    training=read('train.json')
    for k,rules in model['rules'].items():
        assert [string(x) for x in fit.learn(training,k)]==[string(x) for x in rules]
    assert sum(x['run']['attempts'] for x in training)==model['proposals']
    out=[]
    for phase in ['shared','partial']:
        book=read(phase+'.json')
        assert book['totals']==summary(book['rows'])
        assert len(book['rows'])==32
        for r in book['rows']:
            for tag,v in r['runs'].items():
                assert v['attempts']==40+sum(n for i,n in v['stages'])
                assert v['charge']==(v['attempts'] if v['matches']==24 else 24000)
                assert v['ok']==(v['matches']==24)
                assert v['order']==sorted(range(K),key=lambda i:-v['scores'][i])
                if v['ok']:assert v['winner']==r['idx']
                out.append([phase,r['seed'],r['name'],r['idx'],tag,v['order'][0],
                            v['winner'],v['attempts'],v['charge'],v['costs']['inner'],v['matches'],' '.join(v['code'] or [])])
    with (OUT/'results.csv').open('w',newline='') as fp:
        w=csv.writer(fp)
        w.writerow('phase seed task target_index method first_index answer_index attempts charge inner verified24 code'.split())
        w.writerows(out)
    print('8-way searches',len(out))
    qs=read('fresh.json')
    assert len(qs)==128
    for group in ['heldout','confirm','total']:
        rows=[x for x in qs if x['suite']==group or group=='total']
        print(group,len(rows),sum(r['correct'] for r in rows),sum(r['expected'] for r in rows),sum(r['revised'] for r in rows),
              'asks',sum(x.get('q',{}).get('choice') is not None for x in rows),
              'losses',sum(v['correct'] and not v['revised'] for v in rows))
        if group=='total':
            print('failures',Counter(r['task'] for r in rows if not r['revised']))
            print('initial misses',Counter(r['task'] for r in rows if not r['correct']))
            print('cost',sum(x['initial']['attempts'] for x in rows),sum(x['initial']['costs']['inner'] for x in rows),
               sum(x['q']['proposals'] for x in rows if 'q' in x),sum(x['q']['vm']['inner'] for x in rows if 'q' in x),
               round(sum(x['q']['ms'] for x in rows if 'q' in x)))
        for v in rows:
            if 'q' not in v:continue
            scores=v['q']['split']
            assert v['q']['choice']==(scores.index(max(scores)) if scores and max(scores) else None)
            assert len(v['passive'])==(12 if v['q']['choice']!=None else 1)
if __name__=='__main__':check()
