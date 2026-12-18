"""Extract only the four named artifacts, without trusting user-supplied paths in the report."""
from pathlib import Path
import base64
import json
import sys
from verify import verify

source=Path(sys.argv[1])
report=json.loads(source.read_bytes())
for key in ('library.json','dev.json','test.json'):
    with (source.parent/key).open('x') as stream:
        json.dump(report[key],stream,sort_keys=True,indent=2)
        stream.write('\n')
with (source.parent/'weights.npz').open('xb') as stream:
    stream.write(base64.b64decode(report['weights.npz'],validate=True))
verify(source.parent)
