"""Local content-addressed experiment lock. Must be created before test generation."""
from solve import ROOT,PREV,save,load,digest
from pathlib import Path
from datetime import datetime,timezone
def files():
    names='protocol.md solve.py suites.py history.py learn.py mine.py screen.py selection.json candidates.json calibration.json screening.json training.json policy.npz history.json branches.jsonl rollouts.json lock.py final.py legacy.py'.split()
    names+=['../stream-transfer/'+f for f in ('world.py','guide.py','tasks.py')]
    names+=['../observed-ops/'+f for f in ('machine.py','vocabulary.py','episodes.py','results/library.json')]
    return {s:digest(ROOT/s) for s in names}
def check():
    f=load('lock.json')
    assert f['files']==files(),'frozen inputs changed'
    return f
if __name__=='__main__':
    assert not (ROOT/'lock.json').exists()
    save('lock.json',dict(frozen=datetime.now(timezone.utc).isoformat(),files=files()))
    print('frozen',check()['frozen'],digest(ROOT/'lock.json'))
