"""The teacher and fixture builder. The runtime does not import this module."""
from pathlib import Path
from tempfile import TemporaryDirectory
from contextlib import contextmanager
import os,subprocess,random,sysconfig,itertools
from stream import stream

FLAGS='arSp'
KEYS='0123'
def variants():
    return [''.join(ids) for k in range(5) for ids in itertools.combinations(KEYS,k)]
def opts(ids):
    return ''.join(FLAGS[int(j)] for j in ids)
def observe(path,ids):
    flag=opts(ids)
    p=subprocess.run(['/bin/ls']+(['-'+flag] if flag else []),cwd=path,
                      env={'LC_ALL':'C','LANG':'C','PATH':'/usr/bin:/bin'},
                      capture_output=True,check=True)
    if p.stderr:raise RuntimeError('teacher wrote a diagnostic')
    return p.stdout

@contextmanager
def make(entries):
    with TemporaryDirectory() as tmp:
        home=Path(tmp)/'sample';home.mkdir()
        for name,kind in entries:
            p=home/name
            if kind=='D':p.mkdir()
            elif kind=='L':p.symlink_to('missing')
            elif kind=='V':p.symlink_to('visible')
            else:
                with p.open('xb') as f:f.truncate(kind)
        yield home

def training():
    yield [('pine',3),('Bell',1),('mango',7)]
    yield [('read.me',18),('x',2),('.skip',6),('a b',2),('visible','D'),('visible!','D'),('to-dir','V')]
    yield [('M',5),('note',1),('0z',2),('folder','D'),('z',11),('9',1),('A2',1),('A10',4),
           ('...data',11),('other.tab',0),('k',7),('q',0),('nested','D'),('broken','L'),
           ('foo12',2),('foo2',1),('item',3),('file',12),('.tree','D'),('folder.log',17)]
    yield []
    yield [('.internal',3),('.member','D'),('..z',2)]
    yield [('b','D'),('b.txt',1),('b+old',1),('B9',2),('b ',5),('b0',3),('hidden.name',3)]
    yield [('plain',19),('binary',19),('data','D'),('reports','D'),('archive',15),('backup',2)]
    yield [('z','D'),('a',1),('Mid',8),('file10',9),('file2',9),('x.y',18),('blanks ',10)]

def generated():
    yield 'empty',[]
    yield 'hidden',[('.a',3),('..b',2),('.links','D'),('...','D')]
    yield 'strange',[('x',1),('x.',8),('x!',9),('a b',0),('a\nb',12),('a\tb',3),('z\rz',8),
                     ('-l',4),('..X',9),('ñ',7),('λ',5),('文',1),('ä',2),('😀',0),(' col',1)]
    yield 'links',[('visible','D'),('visible-',2),('live','V'),('lost','L'),('.l','L'),('.d','D')]
    yield 'wide',[(f'entry_{i:04d}',i%97) for i in range(1024)]+[(f'.ignored{i}',5) for i in range(40)]
    yield 'long',[('n'*235,0),('-'*150,1),('字'*60,9),('...prefix',15),('data.ext',8)]
    yield 'example',[('src','D'),('src.txt',9),('notes.md',4),('.draft',55),('a b',3),('latest','L')]
    for seed in range(121):
        rng=random.Random(17310+seed)
        entries=[]
        for j in range(rng.randint(1,60)):
            base=rng.choice(['a','.','.','M','e.','_','猫','α','Z','-','5','1',' dir ','...','x\ty','x\ny'])
            name=base+str(j)+rng.choice(['.txt','','.data','-x',' .foo','!',' '])
            k=rng.choice([0,0,1,1,2,2,3,7,17,23,'D','L',rng.randrange(65,5000)])
            entries.append((name,k))
        rng.shuffle(entries)
        yield 'random',entries

def installed():
    root=Path(sysconfig.get_path('stdlib'))
    # Only these unnamed-in-output public package directories. No file content reads.
    for sub in ('asyncio collections concurrent configparser ctypes curses dbm email encodings ensurepip '
                'html http importlib json logging multiprocessing pathlib re sqlite3 string test tkinter tomllib '
                'turtledemo unittest urllib venv wsgiref xml xmlrpc zipfile zoneinfo '
                'email/mime xml/dom xml/etree xml/parsers concurrent/futures importlib/metadata '
                'importlib/resources multiprocessing/dummy compression').split():
        p=root/sub
        if p.is_dir() and not p.is_symlink():yield p
