"""Rebuild locked and post-lock results in an isolated sibling directory."""
import os, sys, tempfile, subprocess, shutil, json, hashlib
from pathlib import Path
for k in ['VECLIB_MAXIMUM_THREADS','OPENBLAS_NUM_THREADS','OMP_NUM_THREADS']:os.environ[k]='1'
import numpy as np
here=Path(__file__).resolve().parent
src=here.parent/'typed-search'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def read(p):return json.loads(p.read_text())
def clean(x):
    if type(x)==list:return [clean(a) for a in x]
    if type(x)==dict:return {k:clean(v) for k,v in x.items() if k not in ('wall_s','ms') and not k.endswith('_ms')}
    return x
def main():
    locked=read(src/'lock.json')
    for f,h in locked.items():assert sha(src/f)==h,f
    inp=['common.py','beam.py','tasks.py','protocol.md']
    parts=[('learn',['policy.npz','training','practice']),('evaluate',['selection']),
           ('final_run',[f'{s}-{seed}' for s in ['known','new'] for seed in [729379,854207]]),
           ('audit',['overlap','call-checks']),('challenge',['known-challenge','new-challenge']),('early',['early']),
           ('strict',['strict-'+s for s in ['new','known','early']]),('question',['question-new','question-known']),
           ('totals',['totals']),('verify',['runs.csv'])]
    inp += [a+'.py' for a,b in parts]
    report=dict(locked=len(locked),python=sys.version.split()[0],numpy=np.__version__,inputs={k:sha(src/k) for k in inp},matched={})
    with tempfile.TemporaryDirectory(dir=here.parent) as tmp:
        root=Path(tmp)
        for k in inp:shutil.copyfile(src/k,root/k)
        for job,files in parts:
            print(job,flush=True)
            subprocess.run([sys.executable,'-B',job+'.py'],cwd=root,check=True,stdout=subprocess.DEVNULL)
            for file in files:
                if file.endswith('npz'):
                    with np.load(src/file,allow_pickle=False) as a,np.load(root/file,allow_pickle=False) as b:
                        assert a.files==b.files and all(np.array_equal(a[k],b[k]) for k in a.files)
                elif file.endswith('csv'):
                    assert sha(root/file)==sha(src/file)
                else:
                    file+='.json'
                    assert clean(read(root/file))==clean(read(src/file)),file
                report['matched'][file]=sha(src/file)
            (here/'replay.json').write_text(json.dumps(report,indent=1)+'\n')
    for f,h in locked.items():assert sha(src/f)==h,f
    print('all comparisons passed')
if __name__=='__main__':main()
