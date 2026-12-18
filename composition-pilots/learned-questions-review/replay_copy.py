"""Run the original implementation in an isolated temporary sibling copy."""
from pathlib import Path
import json, sys, shutil, subprocess, tempfile, hashlib
OUT=Path(__file__).resolve().parent
SRC=OUT.parent/'learned-questions'
def digest(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def main():
    before={f.name:digest(f) for f in SRC.iterdir() if f.is_file()}
    with tempfile.TemporaryDirectory(dir=OUT.parent) as tmp:
        d=Path(tmp)
        for f in before:shutil.copyfile(SRC/f,d/f)
        for script in ('reproduce','results','inspect_rivals','reuse','stress'):
            r=subprocess.run([sys.executable,'-B',script+'.py'],cwd=d,capture_output=True,text=True)
            print(script,r.returncode,r.stdout[:350],flush=True)
            if r.returncode:print(r.stderr.replace(str(d),'TEMP').replace(str(Path.home()),'HOME')[-850:]);raise RuntimeError(script)
        def normalize(x):
            if isinstance(x,dict):return {k:normalize(v) for k,v in x.items() if 'ms' not in k.split('_') and 'seconds' not in k}
            if isinstance(x,list):return [normalize(q) for q in x]
            return x
        checked=['reproduction','results','rivals','example','reuse','stress']
        ok={k:normalize(json.loads((d/(k+'.json')).read_text()))==normalize(json.loads((SRC/(k+'.json')).read_text())) for k in checked}
        assert all(digest(SRC/f)==h for f,h in before.items())
        print(ok,flush=True)
        (OUT/'replay.json').write_text(json.dumps(dict(matches=ok,source=before),indent=2)+'\n')
if __name__=='__main__':main()
