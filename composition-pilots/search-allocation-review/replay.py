"""Rebuild the published experiments in a fresh sibling, leaving the originals intact."""
import os, sys, json, hashlib, tempfile, subprocess, shutil
from pathlib import Path
for k in ['VECLIB_MAXIMUM_THREADS','OPENBLAS_NUM_THREADS','OMP_NUM_THREADS']:os.environ[k]='1'
import numpy as np
here=Path(__file__).resolve().parent
src=here.parent/'search-allocation'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def read(p):return json.loads(p.read_text())
def clean(x):
    if type(x)==list:return list(map(clean,x))
    if type(x)==dict:return {k:clean(v) for k,v in x.items() if k not in ('ms','wall_s','collect_seconds') and not k.endswith('_ms')}
    return x
def main():
    locked={}
    for name in ('freeze','confirm-lock','replication-lock'):
        for k,h in read(src/(name+'.json')).items():
            assert sha(src/k)==h,k
            locked[k]=h
    groups={'restore':['restore'],'fit_allocator':['training','model'],'experiment':['heldout'],
            'cap_check':['half','cap'],'initial':['initial'],'stress':[k+'-stress' for k in ('heldout','half','cap','initial')],
            'confirm':['confirm','confirm-stress'],'layer':['layer-main','layer-confirm'],'trace':['trace'],
            'final':['replication'],'verify':['totals','runs.csv']}
    inputs=[k+'.py' for k in groups]+['engine.py','allocate.py','replication.md','protocol.md']
    out=dict(locked=locked,inputs={k:sha(src/k) for k in inputs},python=sys.version.split()[0],numpy=np.__version__,matched={})
    with tempfile.TemporaryDirectory(dir=here.parent) as tmp:
        root=Path(tmp)
        for k in inputs:shutil.copyfile(src/k,root/k)
        for stage,files in groups.items():
            print('running',stage,flush=True)
            subprocess.run([sys.executable,'-B',stage+'.py'],cwd=root,check=True,stdout=subprocess.DEVNULL)
            for k in files:
                if k.endswith('.csv'):assert sha(root/k)==sha(src/k)
                else:
                    k+='.json'
                    assert clean(read(root/k))==clean(read(src/k)),k
                out['matched'][k]=sha(src/k)
            (here/'replay.json').write_text(json.dumps(out,indent=1)+'\n')
    for k,h in locked.items():assert sha(src/k)==h,k
    print('All matched')
if __name__=='__main__':main()
