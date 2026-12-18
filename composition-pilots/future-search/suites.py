"""Blind source of examples. Only this file and the evaluator see task plans."""
from dataclasses import dataclass
from pathlib import Path
import sysconfig
import hashlib
import random
import subprocess
import itertools

def specs(split):
    if split=='history':
        shapes={
            'select': ['+a sort uniq head','+a sort uniq tail','+a first sort uniq','+a last sort uniq',
                       '+a first uniq count','+a last uniq count','+a up sort uniq','+a low sort uniq',
                       '+a uniq count','+a first','+a last','+a reverse'],
            'exclude':['-a sort uniq','-a first uniq count','-a last uniq count','-a uniq count'],
            'records':['first uniq sort tail','last uniq sort head','first uniq count','last uniq count',
                       'words uniq sort head','words uniq count','low uniq sort','up uniq count'],
            'intersection':['+a +b sort','+a +b first','+a +b last','+a +b uniq count'],
        }
    elif split=='calibrate':
        shapes={'suffixes':['+a sort uniq reverse','+a last sort tail','-a first sort head',
                            '+a first reverse','+a last low','+a +b reverse']}
    elif split=='promote':
        shapes={'screen':['+a first sort uniq tail','+a last sort uniq head',
                          '-a last sort uniq','-a first sort uniq',
                          '+a +b last uniq count','+a +b first uniq count','+a +b sort uniq head',
                          '+a low uniq count','+a up sort tail']}
    elif split=='final':
        # Family split: none of these operator arrangements are generated in
        # discovery, scorer calibration or library screening, even after rebinding.
        shapes={
            'positive_and_negative':['+a -b first uniq count','+a -b last sort uniq'],
            'filter_projected_column':['first +a sort uniq','last +a uniq count'],
            'tokenize_then_select':['words +a uniq sort','words -a uniq count'],
            'discard_before_select':['skip +a first sort uniq','init +a last uniq count'],
            'normalize_before_select':['low +a sort uniq','up +a first uniq count'],
            'rank_distinct':['+a sort uniq skip head','-a sort uniq init tail'],
            'three_arguments':['+a +b -c count','+a -b -c sort'],
            'negative_then_normalize':['-a low first uniq sort','-a up last uniq count'],
        }
    else:raise KeyError(split)
    for family,items in shapes.items():
        for shape in items:
            for i in range(3 if any(word[0] in '+-' for word in shape.split()) else 1):
                code=tuple(w[0]+str((i+'abc'.index(w[1]))%3) if w[0] in '+-' else w for w in shape.split())
                yield family,shape,code

def input_record(rng,n):
    vocab='red mint vine peach lake rose coal ink amber gray sand salt gold corn navy plum brick lime blue pine teal bluejay code dock'.split()
    rng.shuffle(vocab)
    args=tuple(v.encode() for v in vocab[:3])
    rest=vocab[3:]
    rows=[]
    for j in range(n):
        row=rng.choices(rest,k=rng.randint(2,4))
        for k in rng.sample(range(3),3):
            if rng.random()<.47:row.insert(rng.randint(0,len(row)),vocab[k])
        if j<3:row=[vocab[j],rng.choice(rest),vocab[(j+1)%3]]
        if j==3:row=vocab[:3]
        if j==4:row=rng.sample(rest,3)
        if j%6==0:row[1]=row[1].upper()
        if j%7==0:row[-1]=row[-1].upper()
        if j%9==0:row[0]=row[0].upper()
        rows.append((' '.join(row)+'\n').encode())
        if rng.random()<.28:rows.append(rows[-1])
    rng.shuffle(rows)
    # Make both ends informative for exclusion and trimming.
    if n in (12,19) or n>24 and n%4==0: args=tuple(a.upper() for a in args)
    return tuple(rows),args

def oracle(data,args,code):
    rows=[s[:-1] for s in data]
    for op in code:
        if op[0] in '+-':
            rows=[s for s in rows if (args[int(op[1])] in s)==(op[0]=='+')]
        elif op=='uniq':rows=list(dict.fromkeys(rows))
        elif op=='sort':rows=sorted(rows)
        elif op in ('first','last'):rows=[(s.split() or [b''])[0 if op=='first' else -1] for s in rows]
        elif op=='up':rows=[s.upper() for s in rows]
        elif op=='low':rows=[s.lower() for s in rows]
        elif op=='words':rows=[w for s in rows for w in s.split()]
        elif op=='skip':rows=rows[1:]
        elif op=='init':rows=rows[:-1]
        elif op=='head':rows=rows[:1]
        elif op=='tail':rows=rows[-1:]
        elif op=='reverse':rows=rows[::-1]
        elif op=='count':return str(len(rows)).encode()+b'\n'
        else:raise ValueError(op)
    return b''.join(s+b'\n' for s in rows)

def unix(case,code):
    rows,args=case
    data=b''.join(rows)
    cmd={'uniq':['awk','!seen["x"$0]++'],'sort':['sort'],
         'first':['awk','{print $1}'],'last':['awk','{print $NF}'],
         'up':['tr','a-z','A-Z'],'low':['tr','A-Z','a-z'],
         'words':['awk','{for(i=1;i<=NF;++i)print $i}'],
         'skip':['awk','NR>1'],'init':['awk','NR>1{print last}{last=$0}'],
         'head':['head','-n','1'],'tail':['tail','-n','1'],
         'reverse':['awk','{a[NR]=$0}END{for(i=NR;i>0;--i)print a[i]}'],'count':['wc','-l']}
    for op in code:
        if op[0] in '+-':
            argv=['grep','-F']+(['-v'] if op[0]=='-' else [])+['-e',args[int(op[1])].decode()]
        else:argv=cmd[op]
        r=subprocess.run(argv,input=data,capture_output=True,env={'LC_ALL':'C','PATH':'/bin:/usr/bin'})
        assert r.returncode==0 or (argv[0]=='grep' and r.returncode==1)
        data=r.stdout if op!='count' else r.stdout.strip()+b'\n'
    return data

def guard_cases(rng,split):
    n=6 if split!='final' else 12
    for i in range(n):
        yield input_record(rng,rng.randint(24,64))
    yield ((),(b'a',b'b',b'c'))
    yield ((b' A\tb\n',b'\n',b'B b a\n',b'a a a\n',b'a a a\n'),(b'a',b'b',b'A'))
    if split=='final':
        for i,name in enumerate(['heapq','tempfile','reprlib','statistics','calendar','csv']):
            lines=(Path(sysconfig.get_path('stdlib'))/(name+'.py')).read_bytes().split(b'\n')
            rows=tuple(v+b'\n' for v in lines if all(32<=b<127 or b==9 for b in v))
            yield rows,[(b'def',b'self',b'_'),(b':',b'.',b'return'),(b'e',b's',b't')][i%3]

@dataclass
class Task:
    tid:str
    family:str
    shape:str
    code:tuple
    demos:tuple
    goals:tuple
    guards:tuple
    truth:tuple

def suite(split):
    start={'history':10502,'calibrate':23320,'promote':32316,'final':86730}[split]
    for j,(family,shape,plan) in enumerate(specs(split)):
        rng=random.Random(start+j)
        demos=tuple(input_record(rng,n) for n in (9,12,14,17,19,23))
        guards=tuple(guard_cases(rng,split))
        label=lambda cases:tuple(oracle(r,a,plan) for r,a in cases)
        yield Task(f'{split}.{j:02d}',family,shape,plan,demos,label(demos),guards,label(guards))
