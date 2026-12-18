"""Disposable trees and command oracles. No user data or shell text as input."""
import hashlib
import os
import subprocess
import sysconfig
import tempfile
from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path

MODULES = {
    'train': 'keyword token abc stat copy reprlib fnmatch getopt sched graphlib types shlex'.split(),
    'dev': 'glob textwrap csv heapq'.split(),
    'test': 'calendar random difflib os contextlib fractions functools argparse ast dataclasses shutil traceback'.split(),
}
assert len(set(sum(MODULES.values(), []))) == sum(map(len, MODULES.values()))
# The null result, success result, and exit code are distinct observations.
GOALS = ('ls','cd','find','cat','wc','grep','first')
@dataclass(frozen=True)
class Query:
    goal: str
    arg: str
    needle: str = ''

@dataclass(frozen=True)
class Result:
    status: int
    output: bytes
    cwd: str
    previous: str

def queries(i):
    return [
        Query('ls','.'), Query('find','.'), Query('cd','src'),
        Query('ls','.'), Query('cat','module.py'), Query('wc','module.py'),
        Query('grep','module.py','def '), Query('first','module.py','def '),
        Query('first','module.py','NO-SUCH-NEEDLE-999'), Query('grep','module.py','NO-SUCH-NEEDLE-999'),
        Query('find','.'), Query('cd','module.py'), Query('cd','missing'), Query('cd','-'),
        Query('cd','-'), Query('wc','empty'), Query('cat','empty'),
        Query('grep','empty','def '), Query('first','empty','def '), Query('cd','nested'),
        Query('ls','.'), Query('grep','note','alpha'), Query('first','note','alpha'),
        Query('wc','note'), Query('cat','note'), Query('cd','..'),
        *[Query(g,'missing','test') for g in ('cat','wc','grep','first','ls','find')],
        Query('cd','..'), Query('cd','link'), Query('ls','.'), Query('cd','broken'),
        Query('cd','-'), Query('find','.'), Query('cd','src'), Query('wc','tail'),
    ]

@contextmanager
def episode(split, i):
    mod = MODULES[split][i]
    source = Path(sysconfig.get_path('stdlib')) / (mod+'.py')
    data = source.read_bytes()
    assert b'\x00' not in data and data.endswith(b'\n')
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve()
        src = root/'src'
        sub = src/'nested'
        sub.mkdir(parents=True)
        (src/'module.py').write_bytes(data)
        (src/'empty').touch()
        (src/'tail').write_bytes(b'x\ny')
        (src/'.dot').touch()
        (sub/'note').write_bytes(b'before\nalpha 1\nbetween\nalpha 2\n')
        (root/'link').symlink_to('src/nested')
        (root/'broken').symlink_to('nowhere')
        deep = sub
        for d in range(1+i%3+(3 if split=='test' else 0)):
            deep = deep/f'level{d}'
            deep.mkdir()
            (deep/'empty.txt').touch()
        for j in range(2+i%5+(18 if split=='test' else 0)):
            (root/f'file {i}-{j}').touch()
        yield root, queries(i), dict(module=mod,lines=data.count(b'\n'),sha256=hashlib.sha256(data).hexdigest())

def relative(root, node):
    return str(node.relative_to(root))

def local(root, cwd, name):
    # Only the fixture builder supplies operands. Reject any attempted escape.
    path = cwd/name
    if not path.resolve().is_relative_to(root):
        raise ValueError('outside fixture')
    return path

def normalize(goal, output):
    # find order is unspecified here. wc alignment varies by implementation.
    if goal=='find': return b''.join(sorted(output.splitlines(keepends=True)))
    if goal=='wc': return output.strip()
    return output

def references(root, commands):
    env={'LC_ALL':'C','PATH':'/usr/bin:/bin','HOME':str(root)}
    cwd = prev = root
    results=[]
    for q in commands:
        target = prev if q.goal=='cd' and q.arg=='-' else local(root,cwd,q.arg)
        if q.goal=='cd':
            # Physical paths. Supply the previous physical directory for a dash.
            r = subprocess.run(['/bin/sh','-c','cd -P "$1" && pwd -P','teacher',str(target)],
                               cwd=cwd,env=env,capture_output=True)
            if r.returncode==0:
                prev,cwd = cwd, Path(os.fsdecode(r.stdout.rstrip(b'\n')))
            rc,out=int(r.returncode!=0),b''
        else:
            argv = {'ls':['ls','-1',q.arg], 'find':['find',q.arg,'-type','f'],
                    'cat':['cat',q.arg], 'wc':['wc','-l'],
                    'grep':['grep','-F',q.needle,q.arg],
                    'first':['grep','-F','-m','1',q.needle,q.arg]}[q.goal]
            try:
                if q.goal=='wc':
                    with target.open('rb') as stream:
                        r=subprocess.run(argv,stdin=stream,cwd=cwd,env=env,capture_output=True)
                else:
                    r=subprocess.run(argv,cwd=cwd,env=env,capture_output=True)
                rc,out=r.returncode,r.stdout
                if q.goal in ('ls','find','cat'):rc=int(rc!=0)
            except FileNotFoundError:
                assert q.goal=='wc'
                rc,out=1,b''
        results.append(Result(rc,normalize(q.goal,out),relative(root,cwd),relative(root,prev)))
    return results
