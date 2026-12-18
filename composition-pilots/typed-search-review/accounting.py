"""Reconcile individual decisions and compute free choice between available search policies."""
from prefix import *
def read(k):return json.loads((HERE/(k+'.json')).read_text())
def key(v):return (v['seed'],v['flip'],v['task'],v.get('scope'))
def main():
    out={}
    for name,file in [('original','prefix'),('matched','paired'),('fresh',None)]:
        table={}
        if file:
            table={key(r):r['runs'] for r in read(file)['rows']}
        for data in ['dual','priority','revisit']:
            for r in read(data)['rows']:
                if r['suite']!=name:continue
                rec=table.setdefault(key(r),{})
                for k,v in r['runs'].items():
                    if k in rec:
                        assert rec[k]['costs']==v['costs'] and rec[k]['charge']==v['charge'] and rec[k]['code']==v['code']
                    rec[k]=v
        assert len(table)==(48 if name=='original' else 40)
        agg=summ([dict(runs=v) for v in table.values()])
        details={}
        for m in agg:
            wins=Counter()
            for tags in table.values():
                a,b=tags['pair'],tags[m]
                if a['success']!=b['success']:wins['gain' if b['success'] else 'loss']+=1
                if a['success'] and b['success']:wins['common']+=1
                if a.get('raw') and a['raw']==b.get('raw'):wins['same_code']+=1
            details[m]=wins
        check=dict(aggregate=agg,relative_to_pair=details)
        if file:
            calc={}
            for field in ('charge','attempts','inner','uncached'):
                value=lambda r:r.get(field,r['costs'].get(field))
                best=sum(min(value(v['base']),value(v['pair'])) for v in table.values())
                fixed=sum(value(v['pair']) for v in table.values())
                calc[field]=dict(best=best,saved=fixed-best,relative=(fixed-best)/fixed)
            check['free_choice']=calc
            assert all(v['revisit']['success']==v['base']['success'] for v in table.values())
            assert all(not v['last']['success'] or v['revisit']['success'] for v in table.values())
            if name=='original':
                for mode,trace in read('trace').items():
                    v=table[729379,False,'last_line',None][mode]
                    assert trace['attempts']==v['attempts']
                    assert (trace['fits'][0]['code'] if trace['fits'] else None)==v['code']
            else:
                assert all(v['base']['raw']==v['pair']['raw'] for v in table.values())
        out[name]=check
        print(name,details)
    save('accounting',out)
if __name__=='__main__':main()
