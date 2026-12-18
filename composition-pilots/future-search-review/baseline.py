"""Cheap training-only control on the resampled demonstrations. No timing-based selection."""
from fresh import *
from solve import ROW

def main():
    p=policy()
    calls=[r['body'] for r in load('candidates.json')['eligible'] if tuple(r['body']) not in ROW][:3]
    out={'definitions':calls,'draws':{}}
    for seed,trials in families():
        group=out['draws'][seed]={}
        for name,ts in trials.items():
            fits=[]
            for j,t in enumerate(ts):
                r=fit_task(t,pack(calls,ORDER+997*j),'blend',p)
                fits.append({k:r[k] for k in ['valid','program','proposals','raw_steps']})
            rec=group[name]=dict(solves=sum(x['valid'] for x in fits),proposals=sum(x['proposals'] for x in fits),
                                 steps=sum(x['raw_steps'] for x in fits))
            print(seed,name,rec,flush=True)
            rec['fits']=fits
    (OUT/'baseline.json').write_text(json.dumps(out,indent=2)+'\n')
if __name__=='__main__':main()
