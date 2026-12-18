"""Recalculate the outcome tables and export individual comparisons."""
from final import *
import csv
def main():
    seal()
    assert np.allclose(fit(read('training.json'))['weights'],read('model.json')['weights'])
    records=[];totals={}
    for key,n in [('heldout-stress',96),('half-stress',96),('initial-stress',96),
                  ('confirm-stress',64),('layer-main',96),('layer-confirm',64),('replication',64)]:
        data=read(key+'.json')
        rows=data['rows']
        assert len({(r['seed'],r['task'],r['flip'],r['scope']) for r in rows})==len(rows)==n
        assert summarize(rows)==data['totals']
        totals[key]=data['totals']
        for v in rows:
            for tag,r in v['runs'].items():
                assert 0<r['attempts']<=CAP
                if 'lanes' in r:assert sum(r['lanes'])+2==r['attempts']
                assert r['ok']==(r['matches']==48 and r['extra']==24)
                assert r['charge']==(r['attempts'] if r['ok'] else CAP)
                if r['code']:assert vm.flattened(vm.compile_words(PAIR,r['code']))==r['raw']
                events=r.get('events',[])
                records.append([key,v['seed'],int(v['flip']),v['scope'],v['task'],tag,
                    r['attempts'],r['charge'],r['costs']['inner'],r['matches'],r['extra'],
                    int(r['ok']),events[0]['lead'] if events else '',r.get('winner',''),
                    ' '.join(r['code'] or [])])
    with (HERE/'runs.csv').open('w',newline='') as f:
        w=csv.writer(f)
        w.writerow('set seed flip scope task method attempts charge inner checks48 extra24 solved initial_lead winner code'.split())
        w.writerows(records)
    write('totals.json',totals)
    print('Records checked:',len(records))
if __name__=='__main__':main()
