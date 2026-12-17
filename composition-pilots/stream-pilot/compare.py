from score import DIR,SEEDS,write
import csv

def read(path):
    with (DIR/path).open() as f:
        return list(csv.DictReader(f))

def matched():
    data=read('fresh-scores.csv')
    for level in ('short','middle','deep','unrelated','all'):
        sub={(s['seed'],s['i'],s['arm']):s for s in data if s['level']==level or level=='all'}
        for seed in (*map(str,SEEDS),'all'):
            ids=[(s,i) for s,i,a in sub if a=='plain' and (s==seed or seed=='all')]
            for arm in ['recent','mined']:
                diffs=[int(sub[s,i,arm]['success'])-int(sub[s,i,'plain']['success']) for s,i in ids]
                def total(a,k):
                    return sum(float(sub[s,i,a][k]) for s,i in ids)
                yield dict(seed=seed,level=level,arm=arm,tasks=len(ids),rescues=diffs.count(1),regressions=diffs.count(-1),
                        step_factor=total('plain','steps')/total(arm,'steps'),
                        time_factor=total('plain','seconds')/total(arm,'seconds'))

def curve():
    data=read('fresh-scores.csv')+[{**r,'arm':'cold'} for r in read('cold.csv')]
    for seed in (*map(str,SEEDS),'all'):
        for arm in ('plain','cold','mined'):
            for lo,hi in [(1,12),(13,24),(25,36),(37,48),(1,48)]:
                a=[r for r in data if r['arm']==arm and (r['seed']==seed or seed=='all') and lo<=int(r['i'])-56<=hi]
                assert len(a)==(hi-lo+1)*(5 if seed=='all' else 1)
                def total(k):
                    return sum(float(r[k]) for r in a)
                yield dict(seed=seed,arm=arm,first=lo,last=hi,n=len(a),success=int(total('success')),
                         accuracy=total('correct')/(1024*len(a)),steps=total('steps')/len(a),
                         ms=1000*total('seconds')/len(a),library_hits=int(total('hit')))

if __name__=='__main__':
    write('paired.csv',list(matched()))
    write('curve.csv',list(curve()))
    for r in read('paired.csv'):
        if r['arm']=='mined' and (r['level']=='all' or r['seed']=='all'):
            print(*r.values())
    for r in read('curve.csv'):
        if r['seed']=='all' or (r['arm']=='cold' and r['first'] in ('1','37') and r['n']=='12'):
            print(*r.values())
