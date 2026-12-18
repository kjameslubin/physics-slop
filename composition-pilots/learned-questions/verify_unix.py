"""Audit-only correction for whitespace-only rows in the Unix reference."""
from datetime import datetime,timezone
import subprocess
import evaluate
from suites import unix
from core import HERE, engine, read, write
from seal import confirmed

def reference(case,code):
    if 'last' not in code:return unix(case,code)
    i=code.index('last')
    prefix=unix(case,code[:i])
    # If NF is zero, $NF means $0. The stream instruction requires an
    # empty field even when the input record consists only of white space.
    data=subprocess.run(['awk','{if(NF) print $NF; else print ""}'],
                        input=prefix,capture_output=True,check=True,
                        env={'LC_ALL':'C','PATH':'/bin:/usr/bin'}).stdout
    return reference(((data,),case[1]),code[i+1:])

def amendment():
    confirmed()
    change=dict(original=engine.digest(HERE/'freeze.json'),checker=engine.digest(HERE/'verify_unix.py'),
                reason='Unix field check only. Use an empty last field on whitespace-only records. '
                       'Original run stopped during verification of 892631.03. No task or learner changes.')
    if not (HERE/'amendment.json').exists():
        write('amendment.json',dict(change=change,updated=datetime.now(timezone.utc).isoformat()))
    assert read('amendment.json')['change']==change

if __name__=='__main__':
    amendment()
    assert reference(((b'\t\n',b'   \n',b'a b\n'),()),('last',))==b'\n\nb\n'
    evaluate.unix=reference
    evaluate.main()
