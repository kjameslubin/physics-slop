from pathlib import Path
import sys,subprocess,tempfile,hashlib
D=Path(__file__).resolve().parent
BASE=D.parent/'template-pilot'
sys.path.insert(0,str(BASE))
import numpy as np
from layouts import SEEDS,OFFSET,inputs,answer,layout_cases
def save(path,files):
    with path.open('w') as f:
        for a in files:
            rel=a.name if a.parent==D else '../template-pilot/'+a.name
            print(hashlib.sha256(a.read_bytes()).hexdigest(),rel,sep='  ',file=f)
def run():
    files=[D/k for k in ['design.md','build.py','driver.cpp','run.py']]+[BASE/k for k in ['search.cpp','layout.cpp','cases.py','layouts.py','scramble.py']]
    with tempfile.TemporaryDirectory() as td:
        exe=Path(td)/'compare'
        subprocess.run([sys.executable,'-B',str(D/'build.py'),str(exe)],check=True)
        with (D/'fresh.bin').open('wb') as f:
            for seed in SEEDS:
                seed+=240000
                for i,(_,prog,*_) in enumerate(layout_cases(seed)[0]):
                    x=inputs(seed+OFFSET,i)
                    np.c_[x,answer(prog,x)].astype('<i4').tofile(f)
        for g in ('layout','scramble','fresh'):
            binary=(D if g=='fresh' else BASE)/(g+'.bin')
            out=D/(g+'-runs.csv')
            subprocess.run([str(exe),str(binary),str(out)],check=True)
            files.extend([binary,out])
        save(D/'fit.sha256',files)
if __name__=='__main__':run()
