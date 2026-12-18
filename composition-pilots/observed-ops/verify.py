"""Consistency checks on saved evidence. No access to the shell oracle."""
from pathlib import Path
import hashlib
import json
import sys

def verify(root):
    lib=json.loads((root/'library.json').read_text())
    assert hashlib.sha256((root/'weights.npz').read_bytes()).hexdigest()==lib['digest']
    assert len({(g,e) for g,e,a in lib['table']})==len(lib['table'])
    assert len(lib['tokens'])<=lib['slots']
    for r in lib['stats'].values():
        assert r['primitive']['training_macs']==r['expanded']['training_macs']
        assert r['expanded']['max_split_error'] < 1e-5
    used={r['sha256'] for r in lib['meta']}
    for split in ('dev','test'):
        s=json.loads((root/(split+'.json')).read_text())
        here={r['sha256'] for r in s['meta']}
        assert len(here)==len(s['meta']) and not (here&used)
        used.update(here)
        for arm,rows in s['per_seed'].items():
            assert len(rows)==len(lib['stats'])
            for r in rows:
                assert 0<=r['exact']<=s['total']
                assert 0<=r['decisions']<=r['dispatch']<=r['vm']
                assert 0<=r['reads']<=r['observations']
                if arm=='lookup':assert r['decisions']==0
                if arm.startswith('cached'):assert r['decisions']<=len(lib['table']) or r['exact']<s['total']
        for i,row in enumerate(s['examples']['primitive']):
            for arm,examples in s['examples'].items():
                assert examples[i]['goal']==row['goal'] and examples[i]['i']==i
        print(split,'commands',s['total'],'minimum exact',min(row['exact'] for r in s['per_seed'].values() for row in r),
              'maximum command differences from primitives',max(s['mismatches_vs_primitive'].values()))

if __name__=='__main__':
    verify(Path(sys.argv[1] if len(sys.argv)>1 else 'results'))
