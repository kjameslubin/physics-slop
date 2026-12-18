"""Specialize a family of programs from the smaller machine to native code."""
from array import array
from dataclasses import dataclass, asdict
from pathlib import Path
from time import perf_counter
import ctypes as ct, subprocess, tempfile, sys, itertools, json

ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT.parent/'smaller'))
sys.path.insert(0,str(ROOT.parent))
from basis import Machine
from fit import batch
from reference import Teacher

@dataclass(frozen=True)
class Walk:
    cols:tuple
    save:int
    mask:int
    negative:bool
    k:int
    def signature(self):
        names={}
        return [list(names.setdefault(c,len(names)) for c in self.cols),self.save,self.mask,self.negative]
    def code(self):
        p=[]
        for i in range(len(self.cols)+1):
            if i==self.save:p.append('save')
            if i==self.mask:p.append('mask')
            if i<len(self.cols):p.append('step'+str(self.cols[i]))
        return p+['negate']*self.negative+['pop']*self.k

def lower(program,width):
    cursor=0; cols=[]; save=mask=-1;neg=False;k=0
    for op in program:
        if op=='pop':k+=1;continue
        if k:raise ValueError('only terminal pops supported')
        if op=='next':cursor=(cursor+1)%width
        elif op=='negate':neg=not neg
        elif op=='step':cols.append(cursor)
        elif op=='save' and save<0:save=len(cols)
        elif op=='mask' and save>=0 and mask<0:mask=len(cols)
        else:raise ValueError(op)
    if save<0 or mask<=save or (mask-save)%2 or len(cols) not in (2,4) or not 0<k<=64:
        raise ValueError('requires two or four steps, one same-domain save/mask and 1..64 pops')
    return Walk(tuple(cols),save,mask,neg,k)

@dataclass(frozen=True)
class Plan:
    walk:Walk
    fusion:tuple=()
    selection:str='pops'
    def name(self):
        w=self.walk
        return f's{w.save}_m{w.mask}_f'+(''.join(map(str,self.fusion)) or 'off')+'_'+self.selection
    def rule(self,original):
        return dict(signature=original.signature(), save=self.walk.save,mask=self.walk.mask,
                    fusion=self.fusion,selection=self.selection)
def transfer(w,r):
    if r['signature']!=w.signature():raise ValueError('rule does not match')
    p=Plan(Walk(w.cols,r['save'],r['mask'],w.negative,w.k),tuple(r['fusion']),r['selection'])
    if p not in plans(p.walk):raise ValueError('unsupported plan')
    return p

def plans(w):
    slots=[j for j in range(0,len(w.cols),2) if j+1 not in (w.save,w.mask)]
    return [Plan(w,tuple(i for i,bit in zip(slots,bits) if bit),sel)
            for bits in itertools.product([False,True],repeat=len(slots)) for sel in ('pops','select_k')]

def emit(plan,index):
    w=plan.walk
    lines=[f'id query{index}(Walk *w,id q,id *out) {{',
           '    if (!q || q>w->maxid) return 0;',
           '    add(&w->v[0],q,1);']
    a=0;i=0
    while i<=len(w.cols):
        v=f'&w->v[{a}]';other=f'&w->v[{1-a}]'
        if i==w.save:lines.append(f'    save(w,{v});')
        if i==w.mask:lines.append(f'    mask(w,{v});')
        if i==len(w.cols):break
        if i in plan.fusion:
            lines.append(f'    fused(w,{v},{other},{w.cols[i]},{w.cols[i+1]});');i+=2
        else:
            op='values' if i%2 else 'rows'
            lines.append(f'    {op}(w,{v},{other},{w.cols[i]});');i+=1
        a=1-a
    if w.negative:lines.append(f'    negate({v});')
    if plan.selection not in ('pops','select_k'):raise ValueError('unsupported')
    lines.extend([f'    id n={plan.selection}({v},out,{w.k});',f'    reset({v});','    return n;','}'])
    return '\n'.join(lines)

U=ct.c_uint32
V=ct.c_void_p
P=ct.POINTER(U)

class Library:
    def __init__(self,plans):
        start=perf_counter()
        self.plans=list(plans)
        if not self.plans:raise ValueError('empty')
        self.src='\n\n'.join(emit(p,i) for i,p in enumerate(plans))+'\n'
        source=(ROOT/'walk.h').read_text()+'\n'+self.src
        with tempfile.TemporaryDirectory() as td:
            path=Path(td)/'walk.so'
            flags=['-dynamiclib'] if sys.platform=='darwin' else ['-shared']
            cmd=['clang','-O3','-std=c11','-fPIC',*flags,'-x','c','-','-o',str(path)]
            done=subprocess.run(cmd,input=source,text=True,capture_output=True)
            if done.returncode:raise ValueError(done.stderr[:800])
            self.lib=lib=ct.CDLL(str(path))
        lib.prepare.argtypes=[P,U,U,U,U];lib.prepare.restype=V
        lib.release.argtypes=[V];lib.release.restype=None
        self.fns={}
        for i,p in enumerate(plans):
            fn=getattr(lib,'query'+str(i));fn.argtypes=[V,U,P];fn.restype=U
            self.fns[p]=fn
        self.compile_ms=(perf_counter()-start)*1000

class Handle:
    def __init__(self,library,plan,table):
        n=len(table);w=len(table[0])
        if not (0<n<=10000000 and 0<w<=30 and max(plan.walk.cols)<w):raise ValueError('table shape')
        if any(len(row)!=w for row in table):raise ValueError('jagged table')
        self.data=array('I',itertools.chain.from_iterable(table))
        if self.data.itemsize!=4 or min(self.data)<1 or max(self.data)>10000000:raise ValueError('ID range')
        self.library=library;self.fn=library.fns[plan]
        self.out=(U*plan.walk.k)()
        columns=sum(1<<i for i in set(plan.walk.cols[::2]))
        self.ctx=library.lib.prepare((U*len(self.data)).from_buffer(self.data),n,w,max(self.data),columns)
        if not self.ctx:raise MemoryError
    def run(self,q):
        n=self.fn(self.ctx,q,self.out)
        return tuple(self.out[:n])
    def close(self):
        if self.ctx:self.library.lib.release(self.ctx);self.ctx=None

def read(file):return json.loads(file.read_text())
def dump(fn,data):(ROOT/fn).write_text(json.dumps(data,indent=2)+'\n')
def cursor():return read(ROOT.parent/'smaller'/'cursor.json')['program']
