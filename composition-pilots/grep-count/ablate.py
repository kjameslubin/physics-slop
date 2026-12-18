"""Post-hoc removal of inherited actions. No new labels or grammar choices."""
import csv
import json
import random
from collections import Counter
from statistics import median
from engine import ROOT,Demo,fit,ordering
from train import save,N

def main():
    bundle=json.loads((ROOT/'frozen.json').read_text())
    stats=json.loads((ROOT/'scores.json').read_text())
    learned=bundle['source']
    configs={'both':set(), 'omit-line':{'line'}, 'omit-miss':{'no'}, 'omit-hit':{'yes'},
             'omit-matcher-and-miss':{'line','no'}, 'no-parents':set(learned['grep'])|set(learned['wc'])}
    report={}
    csvrows=[]
    for mode,samples in bundle['examples'].items():
        report[mode]={}
        demos=[Demo(x['input'].encode() if x['input']!=None else None,x['pattern'],
                    (x['stdout'].encode(),x['status'])) for x in samples]
        for arm,exclude in configs.items():
            src={g:{s:a for s,a in d.items() if s not in exclude} for g,d in learned.items()}
            counter=Counter()
            steps=[]
            for seed in range(N):
                order=demos.copy()
                random.Random(4700+seed).shuffle(order)
                _,p,work=fit(order,ordering(seed,src,'both'))
                idx=stats['policies'].index(p)
                counter[idx]+=1
                steps.append(work['steps'])
                csvrows.append(dict(mode=mode,ablation=arm,seed=seed,steps=work['steps'],reached_policy=idx))
            hits=sum(stats['hits'][mode][str(k)]['all']*n for k,n in counter.items())
            entry=dict(mean_steps=sum(steps)/N,median_steps=median(steps),percent=100*hits/(N*stats['totals']['all']),
                       policies=counter)
            report[mode][arm]=entry
            print(mode,arm,round(entry['mean_steps'],1),round(entry['percent'],2))
        for check,original in [('both','both'),('no-parents','scratch')]:
            assert report[mode][check]['mean_steps']==bundle['summary'][mode]['uniform'][original]['total_steps']/N
    save('ablation.json',report)
    with (ROOT/'ablation.csv').open('w',newline='') as f:
        w=csv.DictWriter(f,list(csvrows[0]))
        w.writeheader()
        w.writerows(csvrows)
if __name__=='__main__':main()
