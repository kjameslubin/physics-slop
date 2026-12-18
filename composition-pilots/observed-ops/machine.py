"""One streaming interpreter, independent of the action selection method."""
from dataclasses import dataclass
import os
import stat
from episodes import Query, Result, normalize, relative

OPS = ('file','dir','read','next','skip','emit','hidden','match','inspect',
       'descend','countLF','number','sort','close','move','back','ok','no','error')
EVENTS = ('start','dash','ready','line','entry','eof','sent','yes','no',
          'regular','folder','other','closed','empty','done','err')
@dataclass
class Shell:
    root: object
    here: object
    last: object

class VM:
    def __init__(self, sh, q):
        self.sh, self.q = sh, q
        self.event='dash' if q.arg=='-' else 'start'
        self.code=None
        self.stack=[]
        self.output=[]
        self.item=None
        self.buf=b''
        self.total=self.ticks=self.obs=self.reads=self.bytes_seen=0

    def interact(self):
        self.obs+=1

    def cleanup(self):
        while self.stack:
            self.interact()
            self.stack.pop()[0].close()

    def result(self):
        sh=self.sh
        return Result(self.code,normalize(self.q.goal,b''.join(self.output)),
                      relative(sh.root,sh.here),relative(sh.root,sh.last))

    def step(self,op):
        self.ticks+=1
        if self.ticks>50000:
            raise RuntimeError('primitive budget')
        sh=self.sh
        q=self.q
        # Operands come only from the fixed episode generator. There are no
        # arbitrary paths or actions to construct paths outside the fixtures.
        if op in ('file','dir','move','back'):
            if self.event not in ('start','dash'):raise RuntimeError('invalid start')
            p=sh.last if op=='back' else sh.here/q.arg
            if q.arg=='..' and sh.here==sh.root and op!='back':
                self.event='err'
                return
            self.interact()
            try:
                if op=='file':
                    self.stack.append((p.open('rb'),None))
                elif op=='dir':
                    self.stack.append((os.scandir(p),q.arg))
                else:
                    # A virtual physical cwd. Directory validation is local.
                    h=os.open(p,os.O_RDONLY|os.O_DIRECTORY)
                    os.close(h)
                    new=p.resolve()
                    assert new.is_relative_to(sh.root)
                    sh.last,sh.here=sh.here,new
            except OSError:
                self.event='err'
                return
            self.event='ready' if self.stack else 'done'
        elif op in ('read','next'):
            handle,prefix=self.stack[-1]
            if (prefix is None)!=(op=='read'):raise RuntimeError('stream kind')
            self.interact()
            self.reads+=1
            rec=next(handle,None)
            if rec is None:self.event='eof'
            elif op=='read':
                self.buf=rec
                self.bytes_seen+=len(rec)
                self.event='line'
            else:
                self.item=rec
                self.buf=os.fsencode(rec.name)+b'\n'
                self.bytes_seen+=len(self.buf)-1
                self.event='entry'
        elif op=='inspect':
            self.interact()
            mode=self.item.stat(follow_symlinks=False).st_mode
            self.buf=os.fsencode(os.path.join(self.stack[-1][1],self.item.name))+b'\n'
            self.event='folder' if stat.S_ISDIR(mode) else 'regular' if stat.S_ISREG(mode) else 'other'
        elif op=='descend':
            if self.event!='folder':raise RuntimeError('not inspected as folder')
            self.interact()
            self.stack.append((os.scandir(self.item.path),os.path.join(self.stack[-1][1],self.item.name)))
            self.event='ready'
        elif op=='skip':self.event='ready'
        elif op=='match':self.event='yes' if self.q.needle.encode() in self.buf else 'no'
        elif op=='hidden':self.event='yes' if self.buf.startswith(b'.') else 'no'
        elif op=='countLF':
            self.total+=self.buf.count(b'\n')
            self.event='ready'
        elif op=='emit':
            self.output.append(self.buf)
            self.event='sent'
        elif op=='number':
            self.output.append(str(self.total).encode()+b'\n')
            self.event='done'
        elif op=='sort':
            self.output.sort()
            self.event='done'
        elif op=='close':
            self.interact()
            self.stack.pop()[0].close()
            self.event='ready' if self.stack else 'closed' if self.output else 'empty'
        elif op in ('ok','no','error'):
            self.code={'ok':0,'no':1,'error':2}[op]
        else:raise ValueError(op)

def demonstrate(goal,event):
    """Handwritten demonstrations, only used on training trees and checked by real commands."""
    if event=='start':
        if goal=='cd':return 'move'
        return 'dir' if goal in ('find','ls') else 'file'
    if event=='dash':return 'back'
    if event=='err':return 'error' if goal in ('grep','first') else 'no'
    if event=='ready':return 'next' if goal in ('find','ls') else 'read'
    if event=='line':return {'cat':'emit','wc':'countLF'}.get(goal,'match')
    if event=='entry':return 'inspect' if goal=='find' else 'hidden'
    if event=='eof':return 'close'
    if event=='yes':return 'skip' if goal=='ls' else 'emit'
    if event=='no':return 'emit' if goal=='ls' else 'skip'
    if event=='sent':return 'close' if goal=='first' else 'skip'
    if event=='regular':return 'emit'
    if event=='folder':return 'descend'
    if event=='other':return 'skip'
    if event=='done':return 'ok'
    if event in ('closed','empty'):
        if goal=='wc':return 'number'
        if goal=='ls':return 'sort'
        if goal in ('grep','first') and event=='empty':return 'no'
        return 'ok'
    raise ValueError(event)
