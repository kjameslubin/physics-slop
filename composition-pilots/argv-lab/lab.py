"""Argument Lab. An interactive symbolic learner. Only 'exam' runs a reference."""
from dataclasses import dataclass
from pathlib import Path
import json
import os
import shlex
import sys
from time import perf_counter

from learner import Request, Space, key, records

HERE = Path(__file__).resolve().parent
FILES = ('basket.txt','market.txt','paint.txt','station.txt','notes.txt')
SYMBOLS = 'civ'
COLOR = sys.stdout.isatty() and os.getenv('TERM')!='dumb' and 'NO_COLOR' not in os.environ


def ink(code, value):
    return f'\033[{code}m{value}\033[0m' if COLOR else str(value)


def shown(stdout):
    if stdout is None:
        return '(no file)'
    if stdout.endswith('\n') and stdout[:-1].isascii() and stdout[:-1].isdecimal():
        if stdout=='0\n' or not stdout.startswith('0'):
            return stdout[:-1]
    return json.dumps(records(stdout),ensure_ascii=False)


def parse(tokens,files):
    """Supply only ordinary positional operands and an unordered set of letters."""
    flags, args, scanning = set(), [], True
    for word in tokens:
        if scanning and word=='--':
            scanning=False
        elif scanning and len(word)>1 and word.startswith('-'):
            flags.update(word[1:])
        else:
            args.append(word)
            scanning=False
    if flags.difference(SYMBOLS):
        raise ValueError('Use the three short options -c, -i and -v. Use -- before a leading dash.')
    if len(args)!=2 or not all(x.isascii() and x.isprintable() and len(x)<=128 for x in args):
        raise ValueError('Give two short ASCII operands. Try grep apple basket.txt')
    return Request.bind(flags,args,files)


def label(raw):
    try:
        data = json.loads(raw)
    except (ValueError,RecursionError):
        raise ValueError('After => use a number or a list of double-quoted lines.') from None
    if type(data) is int and data>=0:
        return str(data)+'\n'
    if isinstance(data,list) and all(isinstance(s,str) and s.isascii() and
                                   all(c.isprintable() or c=='\t' for c in s) for s in data):
        return ''.join(s+'\n' for s in data)
    raise ValueError('Use [] for no lines, ["a", "b"] for two lines, or a nonnegative integer.')


@dataclass(frozen=True)
class Example:
    command: str
    request: Request
    answer: str
    before: str | None
    elapsed: float


class Run:
    """Persist only aggregate progress and symbolic rules, never typed data."""
    def __init__(self, parent):
        self.path = None
        self.exams = 0
        if parent is not None:
            parent.mkdir(exist_ok=True)
            n=1
            while True:
                folder = parent/f'run-{n:03d}'
                try:
                    folder.mkdir()
                except FileExistsError:
                    n+=1
                else:
                    self.path=folder
                    break

    def write(self,name,lines):
        if self.path:
            target=self.path/name
            tmp=target.with_suffix('.tmp')
            tmp.write_text('\n'.join(lines)+'\n',encoding='utf-8')
            tmp.replace(target)


class Lab:
    def __init__(self, files, parent=None):
        self.files = dict(files)
        self.space = Space(SYMBOLS)
        self.parent = parent
        self.new()

    def new(self):
        self.steps = []
        self.states = [self.space.initial]
        self.run = None
        self.last_exam = None

    @property
    def state(self):
        return self.states[-1]

    def log(self):
        if self.parent is None:
            return
        try:
            if self.run is None:
                self.run = Run(self.parent)
                print(ink('2',f'Progress saved in runs/{self.run.path.name}/'))
            lines = ['example\tflags\tmatched_before\tcandidates\telapsed_ms']
            for i,(item,s) in enumerate(zip(self.steps,self.states[1:]),1):
                lines.append(f'{i}\t{len(item.request.flags)}\t{int(item.before==item.answer)}'
                             f'\t{s.count}\t{item.elapsed:.2f}')
            self.run.write('progress.tsv',lines)
            self.run.write('model.txt',[f'{len(self.steps)} examples, {self.state.count} candidates',
                                        *self.state.lead.describe()])
        except OSError:
            print('Could not save progress. The in-memory lesson is intact.')

    def teach(self,command,request,answer):
        for item in self.steps:
            if item.request==request:
                if item.answer==answer:
                    print('Already taught. No change.')
                else:
                    print('Conflicting label on this input. Nothing changed. Use history and undo.')
                return
        old=self.state
        t=perf_counter()
        prediction=old.lead.predict(request)
        updated=self.space.fit(old,request,answer)
        elapsed=(perf_counter()-t)*1000
        if updated is None:
            print(ink('33','No surviving program fits that answer. Nothing changed.'))
            print('Check the file and exact output, or inspect votes. This language has limits.')
            return
        item=Example(command,request,answer,prediction,elapsed)
        self.steps.append(item)
        self.states.append(updated)
        self.last_exam=None
        correct=prediction==answer
        print(ink('1;36',f'#{len(self.steps):02d}  {command}'))
        print('Before  '+shown(prediction)+'    '+ink('32' if correct else '33','hit' if correct else 'miss'))
        if not correct:
            print('Answer  '+shown(answer))
        print(ink('1;35',f'Candidates  {old.count:,} → {updated.count:,}')+
              ink('2',f'    {elapsed:.1f} ms'))
        if len(self.steps)==1 or old.lead!=updated.lead:
            self.model()
        else:
            print(ink('2','Leading program unchanged.'))
        self.log()

    def model(self):
        print(ink('1;36','Leading program')+ink('2',f'    {self.state.count:,} still fit'))
        for row in self.state.lead.describe():
            print('  '+row)
        if self.state.count==1:
            print('Unique in this search language. Use exam to test transfer.')

    def history(self):
        if not self.steps:
            print('No examples yet.')
            return
        print('  #     Candidates   Before   Request')
        for i,(item,s) in enumerate(zip(self.steps,self.states[1:]),1):
            tag='hit' if item.answer==item.before else 'miss'
            print(f' {i:>2}   {s.count:>12,}   {tag:<6}   {item.command} => {shown(item.answer)}')
        hits=sum(x.answer==x.before for x in self.steps)
        print(f'{hits}/{len(self.steps)} right before learning each example. Use exam for fresh inputs.')

    def predict(self,req,mode):
        if mode=='votes':
            counts=self.space.votes(self.state,req)
            for output,n in counts.most_common(8):
                print(f'{n:>12,}   {shown(output)}')
            print(f'{len(counts)} distinct predictions. Counts are programs, not probabilities.')
            return
        head,marked,sense,selected,action,out=self.state.lead.steps(req)
        if mode=='trace':
            src,other,norm,relation=head
            print('Flags   '+(' '.join('-'+c for c in sorted(req.flags)) or '(none)'))
            print(f'Read    operand {src+1}   {req.args[src]!r}')
            print(f'Test    {norm} · {relation} · {key(req.args[other],norm)!r} · {sense}')
            for i,(line,match) in enumerate(marked or (),1):
                pick=match==(sense=='keep')
                print(ink('32' if pick else '2',f' {i:>2}  {"keep" if pick else "skip"}  {line!r}'))
            print(f'Output  {action}')
        print(ink('1;32','Prediction  ')+shown(out))

    def ask(self):
        """Pick a disambiguating singleton request. Never look up its answer."""
        seen={x.request for x in self.steps}
        probes=[]
        for item in self.steps:
            probes.append(item.request.args)
        for name,text in self.files.items():
            words=text.split()
            if words:
                probes.append((words[0],name))
        best=None
        for args in dict.fromkeys(probes):
            for flag in ('',*self.space.symbols):
                req=Request.bind(flag,args,self.files)
                if req in seen:
                    continue
                counts=self.space.votes(self.state,req)
                if len(counts)-int(None in counts)<2:
                    continue
                score=self.state.count**2-sum(n*n for n in counts.values())
                if best is None or score>best[0]:
                    best=score,req,counts
        if best is None:
            print('No disagreement among the plain and single-flag probes I tried.')
            return
        _,req,counts=best
        tokens=['grep',*['-'+x for x in req.flags]]
        if req.args[0].startswith('-'):
            tokens.append('--')
        print(f'{len(counts)} predictions. Suggested question only, no answer requested from grep.')
        print('teach '+shlex.join([*tokens,*req.args])+' => ...')

    def exam(self):
        if not self.steps:
            print('Teach at least one example first.')
            return
        from judge import exam
        rows,total,misses = exam(parse,tuple(self.states[1:]))
        self.last_exam=misses
        print(ink('1;36','Local grep check  ·  exact stdout  ·  no teaching'))
        if any(len(item.request.flags)>1 for item in self.steps):
            print('This run includes combination training. Only the inputs are held out.')
        else:
            print('No flag combinations taught.')
        print('  #    Candidates    Plain    Single    Pairs    Triple     Total')
        log=['step\tcandidates\tplain\tsingle\tpairs\ttriple\ttotal']
        for n,(s,row) in enumerate(zip(self.states[1:],rows),1):
            fields=[f'{n}/{d}' for n,d in zip(row,total)]
            fields.append(f'{sum(row)}/{sum(total)}')
            print(f' {n:>2}  {s.count:>12,}'+''.join(f'{v:>9}' for v in fields))
            log.append('\t'.join([str(n),str(s.count),*fields]))
        if self.run:
            self.run.exams+=1
            self.run.write(f'exam-{self.run.exams:02d}.tsv',log)
        print('These same test cases are reused on later exams. The model is unchanged.')
        if misses:
            print(f'{len(misses)} misses for the latest leader. Type misses to see up to three.')

    def misses(self):
        if self.last_exam is None:
            print('Run exam first.')
        elif not self.last_exam:
            print('No misses in the last exam.')
        else:
            for tokens,pattern,name,text,actual,want in self.last_exam[:3]:
                print(shlex.join(['grep',*tokens,pattern,name]))
                print('  input     '+shown(text))
                print('  predicted '+shown(actual))
                print('  expected  '+shown(want))

    def handle(self,line):
        line=line.strip()
        if not line or line.startswith('#'):
            return
        parts=line.split(None,1)
        cmd=parts[0]
        arg=parts[1] if len(parts)>1 else ''
        if cmd in ('q','quit','exit'):
            return False
        if cmd in ('?','help'):
            print(HELP)
        elif cmd=='files':
            for name,text in self.files.items():
                print(f' {name:<18} {len(records(text)):>3} lines')
        elif cmd=='cat':
            if arg not in self.files:
                raise ValueError('Use files to see the available names.')
            for index,row in enumerate(records(self.files[arg]),1):
                print(f'{index:>3}  {row!r}')
        elif cmd=='write':
            name,_,raw=arg.partition(' ')
            if not name or not name.isascii() or not name.isprintable() or '/' in name or len(name)>64:
                raise ValueError('Choose a short virtual filename.')
            try:
                text=json.loads(raw)
            except (ValueError,RecursionError):
                raise ValueError(r'Use write test.txt "one\ntwo\n"') from None
            if (not isinstance(text,str) or not text.isascii() or len(text)>4096
                or any(not c.isprintable() and c not in '\n\t' for c in text)):
                raise ValueError('Use ASCII text up to 4096 characters.')
            self.files[name]=text
            print(f'Changed {name} in memory. Earlier examples retain their file contents.')
        elif cmd in ('model','program'):
            self.model()
        elif cmd in ('history','progress'):
            self.history()
        elif cmd=='ask':
            self.ask()
        elif cmd=='exam':
            self.exam()
        elif cmd=='misses':
            self.misses()
        elif cmd=='undo':
            if not self.steps:
                print('No teaching to undo.')
                return
            self.steps.pop()
            self.states.pop()
            self.last_exam=None
            self.log()
            print(f'Last teaching example removed. {self.state.count:,} candidates remain.')
        elif cmd=='new':
            self.new()
            print('Fresh learner. In-memory files kept. Previous progress stays on disk.')
        elif cmd in ('grep','predict','trace','votes','teach','learn'):
            teaching=cmd in ('teach','learn')
            command=line if cmd=='grep' else arg
            if teaching:
                command,sep,raw=command.rpartition('=>')
                if not sep:
                    raise ValueError('Use teach grep WORD FILE => ["one matching line"]')
            elif '=>' in command:
                raise ValueError('Start the line with teach to give evidence.')
            tokens=shlex.split(command)
            if not tokens or tokens[0]!='grep':
                raise ValueError('Try trace grep apple basket.txt')
            request=parse(tokens[1:],self.files)
            if teaching:
                self.teach(command.strip(),request,label(raw.strip()))
            else:
                self.predict(request,cmd)
        else:
            raise ValueError('Unknown lab command. Type ? for help.')


HELP = r"""
  teach grep WORD FILE => ["line 1", "line 2"]    give a complete answer
  teach grep -c WORD FILE => 2                     one printed number
  grep -ivc WORD FILE                              predict only
  trace grep -i WORD FILE                          inspect each decision
  votes grep -v WORD FILE                          compare surviving programs
  model            show the leading rule           history    see progress
  ask              suggest an unlabeled question    undo       remove last label
  files            list the example files          cat NAME   show numbered lines
  write tmp.txt "one\ntwo\n"                       change a virtual file
  exam             score every earlier leader      misses     inspect errors
  new              start a fresh learner           q          quit

Only teach (alias learn) supplies evidence. Quote patterns with spaces.
Use [] for no lines and [""] for one blank line. Numbers and single numeric
lines denote the same output. ASCII literal patterns, one file, flags c i v.
Each example snapshots both operands. Grouped and separate flags are equivalent.
No shell commands run. Only exam calls the local reference on fixed test inputs.
"""


def setup_tab(lab):
    if not sys.stdin.isatty():
        return False
    try:
        import readline
    except ImportError:
        return False
    commands = ('teach','grep','trace','votes','predict','files','cat','write','ask',
                'history','model','exam','misses','new','undo','help','quit')
    def complete(text,index):
        before=readline.get_line_buffer()[:readline.get_begidx()].split()
        if not before:
            choices=commands
        elif len(before)==1 and before[0] in ('teach','trace','votes','predict','learn'):
            choices=('grep',)
        elif text.startswith('-'):
            choices=('-c','-i','-v')
        else:
            choices=lab.files
        choices=[s+' ' for s in choices if s.startswith(text)]
        return choices[index] if index<len(choices) else None
    readline.set_completer_delims(' \t')
    readline.set_completer(complete)
    editline=getattr(readline,'backend','')=='editline' or 'libedit' in (readline.__doc__ or '')
    readline.parse_and_bind('bind ^I rl_complete' if editline else 'tab: complete')
    return True


def bundled():
    result={}
    for name in FILES:
        path=HERE/'files'/name
        if path.resolve()!=path:
            raise ValueError('Expected a regular bundled file.')
        result[name]=path.read_text(encoding='ascii')
    return result


def main():
    lab=Lab(bundled(),HERE/'runs')
    tab=setup_tab(lab)
    print(ink('1;36','Argument Lab')+f'   {lab.state.count:,} possible programs   ·   no examples yet')
    print('Paste the first teach line from lesson.txt. One line or a whole block works.')
    print('Type history for progress. Save exam for the end. Type ? for help or q to quit.')
    print(ink('2','Predictions are stdout lines. The lab never runs your command in a shell.'
              +(' Tab completes.' if tab else '')))
    while True:
        try:
            block=input('lab › ' if sys.stdin.isatty() else '')
        except (EOFError,KeyboardInterrupt):
            print()
            break
        for line in block.splitlines():
            try:
                if lab.handle(line) is False:
                    return
            except (ValueError,RuntimeError,OSError) as exc:
                print(ink('33',str(exc)))


if __name__=='__main__':
    main()
