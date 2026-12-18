"""Reuse the sealed VM. All new files stay in this directory."""
from pathlib import Path
import os,sys,json
for k in ('VECLIB_MAXIMUM_THREADS','OPENBLAS_NUM_THREADS','OMP_NUM_THREADS'):
    os.environ[k]='1'
HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent/'functional-os'))
import transfer as vm
from collections import Counter,defaultdict
import numpy as np
def save(name,obj):
    (HERE/name).write_text(json.dumps(obj,indent=1)+'\n')
def load(name):
    return json.loads((HERE/name).read_text())

def install(lib,t,name,words):
    body=[]
    for w in words:
        matches=[a for a in lib[t] if a[2]==w]
        if len(matches)!=1:raise ValueError((t,w))
        body.append(matches[0])
        t=body[-1][1]
    src=body[0][0]
    assert all(x[2]!=name for x in lib[src])
    lib[src].append((src,t,name,'call',tuple(body)))

def prior():
    # Reconstruct the review's label-free pair mining using only demo fits
    # and the one selected question. No verification flag.
    sources=defaultdict(set)
    def credit(name,r):
        if r['winner'] is None:return
        seq=r['fits'][r['winner']]['code']
        for a,b in zip(seq,seq[1:]):
            if all(w.startswith('f') and w[1:].isdigit() for w in (a,b)):
                sources[a,b].add(name)
    for f in (0,1):
        credit('project',vm.read(f'trial-82507-{f}.json')['experiments']['ordinary']['runs']['defined'])
    for r in vm.read('transfer.json'):credit(r['task'],r['runs']['defined'])
    return [(list(pair),sorted(names)) for pair,names in sorted(sources.items()) if len(names)>=2]

def build():
    defs=vm.read('lessons.json')['definitions']
    lib=vm.library(defs)
    fragments=defaultdict(list)
    # Every non-path, two-instruction suffix of a previous lesson.
    for name,words in defs:
        tail=vm.compile_words(lib,words)[-2:]
        if len(tail)==2 and tail[0][0]!='P':
            fragments[(tail[0][0],*words[-2:])].append(name)
    pairs=prior()
    additions=[('P',pair,src) for pair,src in pairs]+[(t,[a,b],src) for (t,a,b),src in fragments.items()]
    ledger=[]
    for j,(t,body,src) in enumerate(additions,len(defs)):
        name='f'+str(j)
        install(lib,t,name,body)
        ledger.append(dict(name=name,src=t,dst=lib[t][-1][1],body=body,from_tasks=src))
    return lib,ledger

def check():
    assert (vm.OUT/'freeze.json').exists()
    vm.seal()
    assert vm.sha('transfer.py')==vm.read('transfer-freeze.json')['hash']
if __name__=='__main__':
    check()
    print(build()[1])
