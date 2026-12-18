from shared import *
from holdout import FILES,source
from datetime import datetime,timezone

def files():
    amendment()
    names=['shared.py','teacher.py','training.json','action.npz','beam.py','holdout.py','protocol.md',
           'freeze.py','compare.py','../learned-questions/freeze.json','../learned-questions/stress.py',
           '../learned-questions/amendment.json']
    hashes={p:E.digest(HOME/p) for p in names}
    hashes.update({'stdlib/'+k:digest(source(k)) for k in FILES})
    return hashes
def check():
    lock=load('freeze.json')
    assert files()==lock['hashes']
    return lock['frozen']
if __name__=='__main__':
    assert not (HOME/'freeze.json').exists()
    save('freeze.json',dict(frozen=datetime.now(timezone.utc).isoformat(),hashes=files()))
    print(check())
