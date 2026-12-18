"""Replay in a temporary tree, never replacing the source runs."""
from pathlib import Path
from tempfile import TemporaryDirectory
from hashlib import sha256
from shutil import copyfile
import json, subprocess, sys, os

OUT=Path(__file__).resolve().parent
SRC=OUT.parent/'stream-transfer'
def load(path): return json.loads(path.read_text())
files={
    'stream-transfer': 'world.py tasks.py compare.py search.py extended.py guide.py directed.py complete.py controls.py validate.py check.py questions.py blind.json extended.json controls.json directed.json complete.json validation.json questions.json ranker.npz',
    'observed-ops': 'machine.py vocabulary.py episodes.py results/library.json',
    'grep-count': 'cases.py engine.py probes.json scores.json'
}
def copy_inputs(root):
    ids={}
    for name,paths in files.items():
        for p in paths.split():
            rel=Path(name)/p
            src=OUT.parent/rel
            dst=root/rel
            dst.parent.mkdir(parents=True,exist_ok=True)
            copyfile(src,dst)
            ids[str(rel)]=sha256(dst.read_bytes()).hexdigest()
    return ids
def strip_times(x):
    if isinstance(x,list):return list(map(strip_times,x))
    if isinstance(x,dict):return {k:strip_times(v) for k,v in x.items() if k not in ('seconds','training_seconds')}
    return x
def main():
    with TemporaryDirectory() as tmp:
        root=Path(tmp)
        result={'source_sha256':copy_inputs(root)}
        d=root/'stream-transfer'
        for script,out in [('check',None),('validate','validation'),('questions','questions'),('compare','blind'),('extended','extended'),('directed','directed'),('complete','complete'),('controls','controls')]:
            r=subprocess.run([sys.executable,'-B',script+'.py'],cwd=d,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
            if r.returncode: print(r.stderr.replace(str(root),'TEMP').replace(str(Path.home()),'HOME')[-900:]);raise RuntimeError(script)
            exact=True if out is None else strip_times(load(d/(out+'.json')))==strip_times(load(SRC/(out+'.json')))
            print(script,exact,flush=True)
            result[script]=exact
        result['source_stable']=all(sha256((OUT.parent/p).read_bytes()).hexdigest()==h for p,h in result['source_sha256'].items())
        (OUT/'replay.json').write_text(json.dumps(result,indent=2)+'\n')
if __name__=='__main__': main()
