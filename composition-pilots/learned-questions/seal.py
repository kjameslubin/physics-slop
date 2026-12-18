from core import *
from datetime import datetime,timezone

def signatures():
    previous_lock()
    files=['core.py','train.py','qsets.py','qplan.py','seal.py','evaluate.py',
           'protocol.md','bank.json','prior.json','../future-search/lock.json',
           '../future-search-review/probe.py','../future-search-review/replay.py']
    return {k:engine.digest(HERE/k) for k in files}

def confirmed():
    f=read('freeze.json')
    assert signatures()==f['hashes']
    return f['frozen']

if __name__=='__main__':
    assert not (HERE/'freeze.json').exists()
    write('freeze.json',dict(hashes=signatures(),frozen=datetime.now(timezone.utc).isoformat()))
    print(confirmed(),engine.digest(HERE/'freeze.json'))
