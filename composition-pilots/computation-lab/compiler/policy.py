"""Retrospective lifetime-cost estimate using measured rates on the file task."""
from native import ROOT,read
import sys
d=read(ROOT/'benchmark.json')
def estimate(queries,refreshes=1,include_discovery=False):
    if queries<0 or refreshes<1:raise ValueError('Queries must be nonnegative and refreshes positive')
    totals={}
    for name in ('python','direct','static','tuned'):
        fixed=0 if name=='python' else d['cold'][name]['cost_ms']
        metrics=d['medians'][name]
        totals[name]=fixed+refreshes*metrics['setup_ms']+queries*metrics['sweep_ms']/d['queries']
        if include_discovery:totals[name]+=d['original_discovery_ms']
    return min(totals,key=totals.get),totals

if __name__=='__main__':
    for arg in sys.argv[1:] or ['1','512','2000','11982','100000','1000000']:
        total=int(arg)
        win,scores=estimate(total)
        print(total,win,{k:round(v,2) for k,v in scores.items()})
