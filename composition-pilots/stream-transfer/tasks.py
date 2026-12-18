"""A teacher for real pipelines with fixed strings and anonymous arguments."""
import random
import subprocess
import sysconfig
import io
from pathlib import Path
from collections import Counter
from world import BASE,raw_lines,run

# This module is not imported by the enumerator. An integer names a filter argument.
PIPELINES={
    'A':(0,1,'wc'),
    'B':(0,1,2,'wc'),
    'C':(1,2,'sort','unique','wc'),
    'D':(0,'sort','unique'),
    'E':(1,'first2'),
    'F':('reject0','sort','unique'),
    'G':('sort','unique','reverse','first'),
    'H':('left','sort','unique'),
    'I':(2,'right','sort','unique','wc'),
    'J':('wc',),
}
def oracle(case,steps):
    records,args=case
    data=b''.join(records)
    for s in steps:
        if isinstance(s,int):argv=['grep','-F','-e',args[s].decode()]
        elif s=='first2':argv=['grep','-F','-m','1','-e',args[2].decode()]
        elif s=='reject0':argv=['grep','-F','-v','-e',args[0].decode()]
        else:
            argv={'sort':['sort'],'unique':['uniq'],'reverse':['awk','{a[NR]=$0} END {for(i=NR;i>=1;--i)print a[i]}'],
                  'first':['head','-n','1'],'wc':['wc','-l'],
                  'left':['awk','{print $1}'],'right':['awk','{print $NF}']}[s]
        p=subprocess.run(argv,input=data,env={'LC_ALL':'C','PATH':'/usr/bin:/bin'},capture_output=True)
        assert p.returncode==0 or (p.returncode==1 and argv[0]=='grep'),(argv,p.returncode)
        data=p.stdout
        if s=='wc':data=data.strip()+b'\n'
    return data

def generated(seed,n):
    rng=random.Random(seed+23563)
    vocab='peg blue leaf LIME code top ash ii Tag rare note pie box ant mint red frog hold elm wood wind fact dog salt out COPPER'.split()
    rng.shuffle(vocab)
    args=tuple(a.encode() for a in vocab[:3])
    records=[]
    for j in range(n):
        row=rng.sample(vocab[3:],rng.randint(2,5))
        for k,arg in enumerate(vocab[:3]):
            if rng.random()<(.20+.11*((k*2+seed)%6)):
                row.insert(rng.randrange(len(row)+1),arg)
        text=' '.join(row)
        if j%6==0:text='  '+text+' '
        records.append((text+'\n').encode())
        if rng.random()<.25:records.append(records[-1])
    rng.shuffle(records)
    return tuple(records),args

def demos():
    return [generated(i,n) for i,n in enumerate((10,12,8,16,11,18,14,20))]

def heldout():
    for i in range(24):yield 'generated',generated(2900+i,40+i*4)
    for i in range(8):
        records,args=generated(4900+i,17)
        if i==0:records=()
        elif i==1:records=records[:1]
        elif i==2:records=(b'\n',b'  \n')+records
        elif i==3:records=(b'x\n',)*10
        elif i==4:args=(b'x',b'',b'a')
        elif i==5:args=(b'.',b'a',b'a')
        elif i==6:args=(args[0],)*3
        else:records=records*3
        yield 'edge',(records,args)
    names='statistics tempfile pprint contextlib shlex copy reprlib graphlib heapq inspect fileinput random calendar collections dataclasses argparse'.split()
    for i,name in enumerate(names):
        p=Path(sysconfig.get_path('stdlib'))/name
        p=p/'__init__.py' if name=='collections' else p.with_suffix('.py')
        records=raw_lines(p.read_bytes())
        assert records and records[-1].endswith(b'\n') and len(records)<8000
        args=[(b'def ',b'(',b':'),(b'self',b'.',b'='),(b'if ',b'in ',b':'),(b' ',b'e',b't')][i%4]
        yield 'stdlib',(records,args)

def raw_witness(steps):
    prog=[]
    for s in steps:
        if isinstance(s,int):prog.extend([f'arg{s}','has','keep'])
        elif s=='reject0':prog.extend(['arg0','has','reject'])
        elif s=='first2':prog.extend(['arg2','has','keep','first'])
        elif s=='wc':prog.append('countLF')
        else:prog.append(s)
    assert all(s in BASE for s in prog)
    return prog
