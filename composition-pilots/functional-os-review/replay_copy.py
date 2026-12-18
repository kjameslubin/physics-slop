"""Rebuild in isolation and compare measured outputs. Does not change the source directory."""
import hashlib, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path
for key in ('VECLIB_MAXIMUM_THREADS', 'OPENBLAS_NUM_THREADS', 'OMP_NUM_THREADS'):
    os.environ[key]='1'
import numpy as np
here=Path(__file__).resolve().parent
src=here.parent/'functional-os'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def clean(v):
    if isinstance(v,dict):return {k:clean(x) for k,x in v.items() if k!='ms' and not k.endswith('_ms')}
    if isinstance(v,list):return list(map(clean,v))
    return v
def read(p):return json.loads(p.read_text())
def main():
    archive=read(src/'freeze.json')['hashes']
    transfer=read(src/'transfer-freeze.json')
    archive['transfer.py']=transfer['hash']
    for k,h in archive.items():assert sha(src/k)==h,k
    inputs=[k for k in archive if k.endswith(('.py','.md'))]+['controls.py','audit.py','grow.py','reach.py']
    tags=['lessons','controls','scores','transfer','growth','reach']+[f'trial-{s}-{i}' for s in [82507,88241,91721] for i in (0,1)]
    files=inputs+['freeze.json','transfer-freeze.json','raw.npz','defined.npz']+[k+'.json' for k in tags]
    record={'source':{k:sha(src/k) for k in files},'freeze_hashes':len(archive),
            'python':sys.version.split()[0],'numpy':np.__version__,'equal_arrays':{},'equal_reports':[]}
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        for name in inputs:shutil.copyfile(src/name,root/name)
        for f in ['solve','trial','controls','summary','transfer','grow','reach']:
            print('rebuild',f,flush=True)
            args=['-c','import audit; audit.summary()'] if f=='summary' else [f+'.py']
            subprocess.run([sys.executable,'-B',*args],cwd=root,check=True,stdout=subprocess.DEVNULL)
        for f in ['raw.npz','defined.npz']:
            with np.load(src/f,allow_pickle=False) as a, np.load(root/f,allow_pickle=False) as b:
                assert a.files==b.files and all(np.array_equal(a[k],b[k]) for k in a.files),f
                record['equal_arrays'][f]=len(a.files)
        for k in tags:
            f=k+'.json'
            assert clean(read(src/f))==clean(read(root/f)),f
            record['equal_reports'].append(f)
    assert record['source']=={k:sha(src/k) for k in files}
    (here/'replay.json').write_text(json.dumps(record,indent=2)+'\n')
    print('matched',record['equal_reports'])
if __name__=='__main__': main()
