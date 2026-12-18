"""Isolate all write paths in a temporary sibling copy of the measured run."""
from pathlib import Path
import hashlib, json, subprocess, sys, shutil, tempfile
HERE=Path(__file__).resolve().parent
SRC=HERE.parent/'protected-search'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def stable(x):
    if isinstance(x,list):return list(map(stable,x))
    if isinstance(x,dict):return {k:stable(v) for k,v in x.items() if k!='ms' and not k.endswith('_ms')}
    return x
def main():
    sig={p.name:sha(p) for p in SRC.iterdir() if p.is_file()}
    results={}
    with tempfile.TemporaryDirectory(dir=HERE.parent) as root:
        d=Path(root)
        for f in sig:shutil.copyfile(SRC/f,d/f)
        for script,files in [('audit_run',['replay','scores']),('extra_control',['extra_control']),('os_audit',['os_replay']),('compare',['runs'])]:
            r=subprocess.run([sys.executable,'-B',script+'.py'],cwd=d,capture_output=True,text=True)
            if r.returncode:
                print(r.stderr.replace(str(d),'test').replace(str(Path.home()),'HOME')[-1000:]);raise RuntimeError(script)
            print(script,r.stdout[-180:],flush=True)
            for f in files:
                a,b=(json.loads((path/(f+'.json')).read_text()) for path in [SRC,d])
                results[f]=stable(a)==stable(b)
                print(f,results[f],flush=True)
    assert all(sha(SRC/f)==v for f,v in sig.items())
    (HERE/'replay.json').write_text(json.dumps({'matched':results,'sha256':sig},indent=2)+'\n')
if __name__=='__main__':main()
