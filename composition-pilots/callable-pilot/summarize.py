"""Paired search costs, per-example predictions, and a small set of readable traces."""
import csv
from score import writecsv
from learner import DIR,np
from tasks import TASKS,op

def rows(file):
    with (DIR/file).open() as f:
        return list(csv.DictReader(f))

def costs():
    panel=rows('challenge.csv')
    for arm in ('E','raw','repeat','table','nested'):
        data=[a for a in panel if a['arm']==arm]
        assert len(data)==30
        def total(k):
            return sum(int(a[k]) for a in data)
        def avg(k):
            return sum(float(a[k]) for a in data)/len(data)
        yield dict(arm=arm,successes=sum(int(a['correct'])>=.95*int(a['n']) for a in data),
                   same_program=total('identical'),hits=total('correct'),n=total('n'),
                   accuracy=total('correct')/total('n'),worst=min(int(a['correct'])/int(a['n']) for a in data),
                   gmac=(avg('macs')+avg('decode'))/1e9,network_gmac=avg('macs')/1e9,
                   including_e=(avg('first')+avg('first_decode'))/1e9,
                   ms=avg('seconds')*1000,ms_with_e=avg('first_seconds')*1000)

def examples():
    p=np.load(DIR/'predictions-17.npz')
    matches=p['F_nested_64']==p['F_truth']
    other=p['F_substitute_64']==p['F_truth']
    for i in [0,1,np.flatnonzero(matches&~other)[0],np.flatnonzero(~matches)[0]]:
        x,u,v=map(int,p['F_inputs'][i])
        state=[x]
        for t in TASKS['F']:
            state.append(int(op(t//2,state[-1],(u,v)[t%2])))
        assert state[-1]==p['F_truth'][i]
        yield dict(seed=17,index=i,x=x,u=u,v=v,simulator_path=' '.join(map(str,state)),truth=state[-1],
                   nested=p['F_nested_64'][i],student=p['F_substitute_64'][i],flat=p['F_flat_64'][i])

if __name__=='__main__':
    writecsv('challenge-summary.csv',list(costs()))
    writecsv('examples.csv',list(examples()))
