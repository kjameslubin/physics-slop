"""Fast checks on raw records, including an independent accounting of rewards."""
from final_run import *
import csv
def main():
    check();freeze()
    summary=load('totals.json')
    early=load('strict-early.json')
    out=[]
    for split,n in [('known',32),('new',48),('early',48)]:
        rows=load('strict-'+split+'.json')
        assert len(set((v['seed'],v['name'],v['flip']) for v in rows))==len(rows)==n
        for name in rows[0]['runs']:
            solved=reward=0
            for v in rows:
                r=v['runs'][name]
                good=r['strict'] if split=='early' else 0 in r['strict_valid']
                at=r['fits'][0]['at'] if r['fits'] else None
                charge=at if good else 24000
                solved+=int(good)
                reward+=charge
                if split!='early':
                    assert r['strict_success']==(r['winner'] in r['strict_valid'])
                    assert r['first']==(0 in r['valid'])
                    assert set(r['strict_valid'])<=set(r['valid'])
                out.append([split,v['seed'],v['name'],int(v['flip']),name,at,int(good),charge,
                     r['attempts'],r['costs']['inner'],' '.join(r['fits'][0]['code']) if r['fits'] else '',
                     r.get('strict_success','')])
            result=summary[split]['all'][name]
            assert result['verified_charge']==reward and result['verified']==solved
    for v in early:
        a,b=[v['runs'][tag] for tag in ('recent_base','recent')]
        assert a['strict']==b['strict']
        if a['strict']:assert a['fits'][0]['raw']==b['fits'][0]['raw']
    assert len(out)==816
    with (HERE/'runs.csv').open('w',newline='') as f:
        w=csv.writer(f)
        w.writerow('split seed task flip arm first_attempt strict_first charged attempts inner first_code strict_question'.split())
        w.writerows(out)
    print('Verified',len(out),'search records')
if __name__=='__main__':main()
