"""Cross-check repository inputs, paired costs, pilot charges, programs, and choices."""
from compare import *
from hashlib import sha256
def check():
    src=HERE.parent/'search-allocation'
    for key in ('locked','inputs','matched'):
        for p,h in read('replay')[key].items():assert sha256((src/p).read_bytes()).hexdigest()==h,p
    report={}
    for name in ('original','fresh','shared','duplicate','mirror'):
        d=read(name)
        rows=d['rows']
        assert stats(rows)==d['totals']
        assert len(rows)==len(set((v['scope'],v['seed'],v['task'],v['flip']) for v in rows))
        totals={}
        for tag,summary in d['totals'].items():
            rr=[v['runs'][tag] for v in rows]
            x=dict(correct=summary['correct'],charge=summary['charge'],by10k=summary['by10000'],
                   inner=summary['inner'],uncached=sum(r['costs']['uncached'] for r in rr))
            same=0
            decisions=[]
            for v,r in zip(rows,rr):
                assert 0<r['attempts']<=24000 and r['charge']==(r['attempts'] if r['ok'] else 24000)
                assert r['ok']==(r['matches']==48 and r['extra']==24)
                if r['code']:assert vm.flattened(vm.compile_words(PAIR,r['code']))==r['raw']
                same+=int(r['raw']==v['runs']['learn192']['raw'])
                if 'stages' in r:
                    assert r['probe_cost']+sum(a[1] for a in r['stages'])==r['attempts']
                    assert r['probe_cost']==(11 if tag in ('four','ranked') else 56)
                if 'lanes' in r:
                    assert sum(r['lanes'])+2==r['attempts']
                    e=r['events'][0]
                    decisions.append((e['lead']==int(v['scope']=='config'),e['p']==.5,e['x'][0]==e['x'][1]))
            x['same_expansion_as_learn192']=same
            assert same==len(rows)
            if decisions:
                x.update(correct_scope_first=sum(a[0] for a in decisions),ties=sum(a[1] for a in decisions),
                         same_observation=sum(a[2] for a in decisions))
            if tag in ('serial','half','four','ranked'):
                x.update(clear=sum(r['clear'] for r in rr),switches=sum(len(r['stages'])>1 for r in rr))
            totals[tag]=x
        if name=='shared':
            assert all(v['original']['learn192']['raw']==v['runs']['learn192']['raw'] for v in rows)
            totals['before']=stats([dict(runs=v['original']) for v in rows])
        report[name]=totals
    write('accounting',report)
    for name,v in report.items():
        print(name,[(k,x.get('charge'),x.get('correct_scope_first'),x.get('same_observation')) for k,x in v.items()])
if __name__=='__main__':check()
