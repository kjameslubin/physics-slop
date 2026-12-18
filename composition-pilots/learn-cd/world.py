"""Read-only graph snapshots and a real zsh teacher on isolated temporary trees."""
import os, sys, subprocess, tempfile, random, json, hashlib
from pathlib import Path
from dataclasses import dataclass
from contextlib import contextmanager

ROOT=Path(__file__).resolve().parent
PREVIOUS=ROOT.parent/'learn-ls'
sys.path.insert(0,str(PREVIOUS))
from stream import stream
from language import apply,select,wire

def model_digest():
    return hashlib.sha256((PREVIOUS/'model.json').read_bytes()).hexdigest()

LIB=json.loads((PREVIOUS/'model.json').read_text())

@dataclass(frozen=True)
class State:
    here:tuple
    last:tuple

@dataclass(frozen=True)
class Result:
    ok:bool
    state:State
    physical:tuple|None

@dataclass
class Graph:
    entries:dict             # physical parent -> unfiltered records
    info:dict                # physical child -> record
    links:dict               # link -> target, or None for broken links
    home:tuple
    start:State
    def target(self,node):return self.links.get(node,node)
    def locate(self,path):
        if path is None:return None
        node=()
        for name in path:
            node=self.target(node+(name,))
            if node is None or node not in self.info:return None
        return node

@contextmanager
def tree(dirs,files,links,home,here,last):
    """Links are constructed from known endpoint IDs. No host path resolver in a candidate."""
    with tempfile.TemporaryDirectory() as t:
        root=Path(t).resolve()
        dirs=[(),*dirs]
        for d in dirs:root.joinpath(*d).mkdir(exist_ok=True,parents=True)
        for p,n in files.items():
            if n=='fifo':os.mkfifo(root.joinpath(*p))
            else:
                with root.joinpath(*p).open('xb') as f:f.truncate(n)
        for p,to in links.items():
            name=root.joinpath(*p)
            ref='no-such-child' if to is None else os.path.relpath(root.joinpath(*to),name.parent)
            name.symlink_to(ref)
        rows={d:tuple(stream(root.joinpath(*d))) for d in dirs}
        info={d+(os.fsdecode(r[0]),):r for d,v in rows.items() for r in v if r[0] not in (b'.',b'..')}
        info[()]=next(r for r in rows[()] if r[0]==b'.')
        yield root,Graph(rows,info,links,home,State(here,last))

# Operands are arguments, never shell text. Keep shell state between actions.
SCRIPT=r'''
builtin cd -- "$1" || exit 91
shift
builtin printf '%s\0%s\0' "$PWD" "$OLDPWD"
while (( $# )); do
    mode=$1
    shift
    if [[ $mode = noarg ]]; then
        builtin cd >/dev/null 2>&1
        code=$?
    else
        builtin cd -- "$1" >/dev/null 2>&1
        code=$?
        shift
    fi
    phys=$(builtin pwd -P)
    builtin printf '%d\0%s\0%s\0%s\0' "$code" "$PWD" "$OLDPWD" "$phys"
done
'''
def teacher(root,g,commands):
    args=[]
    for cmd in commands:
        if cmd is None:args.append('noarg')
        else:
            op=str(root)+cmd if cmd.startswith('/') else cmd
            args.extend(['arg',op])
    env={'PATH':'/usr/bin:/bin','LC_ALL':'C','HOME':str(root.joinpath(*g.home)),
         'OLDPWD':str(root.joinpath(*g.start.last))}
    res=subprocess.run(['/bin/zsh','-f','-c',SCRIPT,'experiment',str(root.joinpath(*g.start.here)),*args],
                       cwd=root.joinpath(*g.start.last),env=env,capture_output=True,check=True)
    assert not res.stderr
    tokens=res.stdout.split(b'\0')
    assert tokens[:2]==[os.fsencode(root.joinpath(*p)) for p in (g.start.here,g.start.last)]
    tokens=tokens[2:]
    assert len(tokens)==4*len(commands)+1
    def parse(s):
        p=Path(os.fsdecode(s))
        if not p.is_relative_to(root):raise ValueError('unexpected path outside fixture')
        return tuple(p.relative_to(root).parts)
    return [Result(tokens[i]==b'0',State(parse(tokens[i+1]),parse(tokens[i+2])),parse(tokens[i+3]))
            for i in range(0,len(tokens)-1,4)]

def tutorial(extra=False):
    base=('box',)
    dirs=[base,('home',),('other',),('archive',),('archive','leaf'),('box','folder','nested')]
    dirs.extend(base+(d,) for d in ('folder','visible','.hidden','two words','Γ','blank','d0','.d','job'))
    files={base+(f,):n for f,n in [('plain',9),('paper',0),('.memo',8),('x.md',64),
                                   ('empty',0),('data',1),('a b',5),('log',3),('hi',9)]}
    links={base+(s,):d for s,d in [('alias',('archive','leaf')),('linkdir',('other',)),
                                   ('shortcut',base+('visible',)),('dead',None),
                                   ('linkfile',base+('plain',)),('.short',base+('folder',))]}
    links[('archive','via')]=base+('folder',)
    if extra:
        dirs.append(base+('first\nsecond',))
        files[base+('pipe-in',)]='fifo'
    return tree(dirs,files,links,('home',),base,('other',))

def names():
    return ['folder','visible','.hidden','two words','Γ','blank','d0','.d','job',
            'plain','paper','.memo','x.md','empty','data','a b','log','hi',
            'alias','linkdir','shortcut','dead','linkfile','.short','unknown','lost','missing']

def path_training():
    return ['folder','nested','..','..','alias','..','unknown/..','plain/..','folder/../visible',
            '/archive/via','..','/box','-','-',None,'-','./folder//nested/..','.','..',
            'linkfile','dead','alias/../visible','/other','/box/blank','..','no','/box/alias','..',
            'folder/./nested','../..',None,'/box/alias','-','-','..']

def sample(seed):
    rng=random.Random(seed+3825)
    a='base'+str(seed);b='storage'+str(seed);h='home'+str(seed);leaf='node'+str(seed)
    x=(a,);y=(b,);z=(h,)
    names=['field '+str(seed),'.cache'+str(seed),'pack.'+str(seed),'β'+str(seed),'run-'+str(seed)]
    rng.shuffle(names);p,q,r,s,u=names
    deep=x+(p,leaf)
    dirs=[x,y,z,y+(leaf,),deep]
    dirs.extend(x+(name,) for name in names)
    dirs.extend(deep+(f'level{i}',) for i in range(1+seed%3))
    dirs.append(x+('line\nbreak',))
    files={x+(f,):n for f,n in [('readme',64),('.private',0),('text',rng.randrange(300)),('f\nx',1)]}
    files[x+('channel',)]='fifo'
    links={x+('portal',):y+(leaf,),x+('tunnel',):deep,x+('file alias',):x+('text',),
           x+('gone',):None,x+('.alias',):x+(r,),y+('link',):x+(q,)}
    home='/'+h;root='/'+a
    # The first sessions stay in the normal name domain. The last isolates newline handling.
    sessions=[
      ('ordinary',[p,leaf,'level0','..','../..',q,'..',s,'..',u,'..',r,'..',
                   'readme','.private','not-here','text',p+'//'+leaf+'/../', './..','.',None,'-',home,'-']),
      ('links',['portal','..','portal/..','tunnel/../'+q,'..','file alias','gone','.alias','..',
                '/'+b+'/link','..',root+'/tunnel','-', '-', '..','portal/../'+p,leaf,'../..']),
      ('state',[None,'-','-',root,'-','-',root+'/nope',p+'/../'+r,'..',p+'/bad/..',
                'readme/..','missing/../'+p,root+'/portal',None,'-','..',root+'/./'+s,'..','']),
      ('pipe',['channel',root,'channel/..',root,'channel',root]),
      ('newline',['line\nbreak',root,'f\nx',root+'/line\nbreak','..','line','break',root])]
    candidates=names+['portal','tunnel','gone','file alias','readme','text','no-such','bad','.alias']
    extra=[]
    for _ in range(15):
        item=rng.choice(candidates)
        extra.extend([root+'/'+item, rng.choice([None,'-',root,home,'.'])])
    sessions.append(('mixed',extra))
    return tree(dirs,files,links,z,x,y),sessions
