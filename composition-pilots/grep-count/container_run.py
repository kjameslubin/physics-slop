"""Reproduce in a fresh scratch directory. Only use staged sources and old weights."""
from pathlib import Path
import json
import tempfile
import shutil
import subprocess
import sys
import platform

with tempfile.TemporaryDirectory() as d:
    folder=Path(d)/'pilot'
    shutil.copytree(Path(__file__).resolve().parents[1]/'observed-ops',folder/'observed-ops')
    current=folder/'grep-count'
    current.mkdir()
    for src in Path(__file__).resolve().parent.glob('*.py'):
        shutil.copyfile(src,current/src.name)
    for script in ('train','probe','evaluate','ablate','compose','verify'):
        subprocess.run([sys.executable,'-B',script+'.py'],cwd=current,stdout=sys.stderr,check=True)
    results={p.name:json.loads(p.read_text()) for p in current.glob('*.json')}
    results.update({p.name:p.read_text() for p in current.glob('*.csv')})
    results['platform']=platform.system()
    print(json.dumps(results))
