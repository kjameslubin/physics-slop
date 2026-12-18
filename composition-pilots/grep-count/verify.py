"""Verify the saved reports, then replay a sample through a standalone learner process."""
import csv
import json
import subprocess
import sys
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory
from engine import ROOT,read_source
from evaluate import tests
from cases import MODES,put,utility

def load(name):return json.loads((ROOT/name).read_text())
def main():
    scores=load('scores.json')
    actual=load('cases.json')
    src,digest=read_source()
    assert len(actual)==scores['totals']['all']==368
    for label,prefix in [('six',''),('seven','extra-')]:
        f=load(prefix+'frozen.json')
        assert f['weights_sha256']==digest and f['source']==src
        assert len(f['examples']['fixed'])==len(f['examples']['basic'])==(6 if not prefix else 7)
        rows=list(csv.DictReader((ROOT/(prefix+'search.csv')).open()))
        assert len(rows)==2800
        for mode in MODES:
            for criterion,s in f['summary'][mode].items():
                seeds={}
                for arm,r in s.items():
                    selected=[q for q in rows if q['order']==criterion and q['goal']==mode and q['arm']==arm]
                    assert len(selected)==100
                    assert sum(int(q['steps']) for q in selected)==r['total_steps']
                    for q in selected:
                        assert seeds.setdefault(q['seed'],q['permutation'])==q['permutation']
                    counts=Counter(scores['policies'].index(f['policies'][int(q['policy'])]) for q in selected)
                    points=sum(scores['hits'][mode][str(k)]['all']*n for k,n in counts.items())
                    assert points/100==scores['summary'][label][mode][criterion][arm]['mean_exact']
                assert len(seeds)==100
    probes=load('probes.json')
    for m in MODES:
        assert len(probes[m]['questions'])==1
        assert all(r['perfect']==100 for r in scores['summary']['seven'][m]['uniform'].values())
    n=0
    with TemporaryDirectory() as tmp:
        root=Path(tmp)
        for idx,(group,name,data,pat) in enumerate(tests()):
            if idx%37 and group!='edge' and not(group=='missing' and name=='0'):continue
            path=put(root,data)
            for mode in MODES:
                oracle=utility(path,pat,mode)
                command=[sys.executable,'-B',str(ROOT/'learned_count.py')]
                if mode=='fixed':command.append('-F')
                p=subprocess.run([*command,'-e',pat,'input'],cwd=root,capture_output=True)
                assert not p.stderr and (p.stdout,p.returncode)==oracle,(idx,mode)
                n+=1
    print('Verified 5,600 paired search records, frozen model hashes, extra probes and',n,'fresh CLI comparisons')
if __name__=='__main__':main()
