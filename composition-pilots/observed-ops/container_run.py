"""Run the whole protocol. Return evidence as a single JSON object on stdout."""
import base64
import contextlib
import json
from pathlib import Path
import sys
import tempfile
from run import learn,evaluate
from verify import verify

def main():
    with tempfile.TemporaryDirectory() as tmp:
        results=Path(tmp)
        with contextlib.redirect_stdout(sys.stderr):
            learn(results)
            evaluate(results,'dev')
            evaluate(results,'test')
            verify(results)
        output={f:json.loads((results/f).read_text()) for f in ['library.json','dev.json','test.json']}
        output['weights.npz']=base64.b64encode((results/'weights.npz').read_bytes()).decode('ascii')
        print(json.dumps(output))

if __name__=='__main__':
    main()
