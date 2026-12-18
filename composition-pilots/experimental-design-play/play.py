"""Run typed programs or teach by example on disposable directory trees."""
import sys
import json
import shlex
import re
from pathlib import Path
from tempfile import TemporaryDirectory
from collections import Counter
from contextlib import contextmanager, ExitStack
from dataclasses import dataclass, replace
import console_ops as ui
import practice
import sample_trees as samples

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "experimental-design-count-check"))
import run as audit

audit.check_source()
sys.path.insert(0, str(audit.SRC))
import confirm_edits as ex

LIB = ui.library(ex.PAIR)
STOP_AFTER = 2
ROW = audit.read(audit.SRC/'fresh-counts.json')['rows'][0]
ARM = ROW['arms']['typed']
SCRIPT = audit.read(audit.SRC/'typed.json')['I']['actions']
CODES = ROW['search']['programs']
PROGS = [ex.vm.compile_words(ex.PAIR, words) for words in CODES]
LABELS = ['Top-level items', 'Top-level files', 'All files', 'All .txt files']
VALID = [ROW['valid'][k] for k in audit.KINDS]
audit.require((ROW['seed'], ROW['scope'], ROW['flip']) == (9532742, 'current', False), 'Wrong example')
audit.require(SCRIPT == ARM['info']['actions'] and len(PROGS) == 107, 'Wrong candidates or edits')


@contextmanager
def fixture(step, additions=()):
    """Create a fresh, private copy for a single evaluation."""
    if not isinstance(step,practice.Folder) and not 0 <= step <= 8:
        raise ValueError('Choose a step from 0 to 8.')
    with TemporaryDirectory(prefix='counter-') as tmp:
        root = Path(tmp)
        source, dirs, suffix = ex.fixture(root/'base', ROW['seed'], 0, False, 'counts')
        where = ex.focus(source, PROGS)
        audit.require(source.root.joinpath(*where) == dirs['current'], 'Wrong directory')
        actions = () if isinstance(step,practice.Folder) else SCRIPT[:step]
        disk = ex.mutate(root/'trial', source, where, actions)
        home = disk.root.joinpath(*where)
        if isinstance(step,practice.Folder):
            home.rename(root/'unused')
            home.mkdir()
            for i,relative in enumerate(step.paths):
                if relative.endswith('/'):
                    (home/relative).mkdir(parents=True,exist_ok=True)
                elif step.contents:
                    ex.vm.emit(home/relative,step.contents[i])
                else:
                    ex.vm.emit(home/relative)
        for index, (kind, name) in enumerate(additions):
            if kind=='write':
                name,text = parse_write(name)
            elif kind in ('mv','rm'):
                paths = shlex.split(name)
                if len(paths)!=(2 if kind=='mv' else 1):
                    raise ValueError('Use mv OLD NEW or rm NAME.')
                src = home.joinpath(*practice.path_parts(paths[0].removesuffix('/')))
                if not src.resolve().is_relative_to(home.resolve()) or not src.exists():
                    raise ValueError('Select a name in the displayed folder.')
                if kind=='rm':
                    # Only move an entry out of this disposable copy.
                    src.rename(root/f'away-{index}')
                    continue
                name = paths[1].removesuffix('/')
            elif kind not in ('file','dir'):
                raise ValueError('Unknown tree edit.')
            parts = practice.path_parts(name)
            dest = home.joinpath(*parts)
            if not dest.resolve().is_relative_to(home.resolve()):
                raise ValueError('Choose a name inside the example folder.')
            if kind=='write':
                if dest.is_dir():
                    raise ValueError('Choose a file, not a directory.')
                ex.vm.emit(dest,text)
                continue
            if dest.exists():
                raise ValueError('Choose a new name inside the example folder.')
            if kind=='mv':
                if dest.is_relative_to(src):
                    raise ValueError('Cannot move a folder into itself.')
                dest.parent.mkdir(parents=True,exist_ok=True)
                src.rename(dest)
            elif kind == 'dir':
                dest.mkdir(parents=True)
            else:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.touch(exist_ok=False)
        yield disk, home, suffix


def example(step, additions=(), codes=CODES):
    with fixture(step, additions) as (disk, home, suffix):
        programs = PROGS if codes is CODES else [ex.vm.compile_words(LIB,c) for c in codes]
        answers = [ui.evaluate(ex.vm,disk,p) for p in programs]
        if step==8 and not additions and codes is CODES:
            audit.require([list(x) if x else None for x in answers] == ARM['pred'], 'Saved replay changed')
        names = audit.snapshot(home)
        contents = tuple((name,(home/name).read_text()) for name in names if not name.endswith('/'))
        return dict(names=names, contents=contents, counts=audit.independent(home,suffix),
                    pred=[y[1] if y and y[0] in ('I','S','SS') else None for y in answers])


def starting():
    return list(range(len(PROGS))), list(range(4))


def keep(state, data, answer):
    programs, rules = state
    return ([i for i in programs if data['pred'][i]==answer],
            [i for i in rules if data['counts'][i]==answer])


HELP = """
Load a folder without changing your answers
  samples              list the prepared projects
  sample day           load the day shift. Also try night, rush, logs or inbox.
  reset                discard edits to the displayed folder
  home                 return to the starting tree and keep your lesson

Inspect this tree
  tree                 show the folder and its children
  files                show file paths and contents in f7 order, starting at 0
  cat start.cfg        show a file line by line. You can give several names.
  counts               show the four example counts
  programs             show saved functions and current candidates
  library              list saved functions and what each returns here
  library f7           show its definition, input type and output type
  programs all         list all survivors, or filter with 'programs f7'
  predict              group predictions with one example per result

Run programs without teaching
  run                  run the first survivor
  run 2                run program #2, even if a previous answer removed it
  run f7               list all files, including files inside folders
  run f7 map(read)     read each file
  run f7 map(read) enumerate charAt fill(nul)
                       pick character i of string i, starting at 0. Fill gaps with NUL.
  run f8 count         count files ending in .txt at any depth
  run entries filter(dir) count   count top-level folders
  run f2 first chars first       first character of the first name
  run f7 maxDepth      first file at the greatest depth in this tree
  run entries filter(dir) first orSelf(f7) maxDepth base chars last
                       last character from the deepest file in the first folder
                       or from that folder's name when it contains no files
  trace f8 count       show every intermediate result
  ops                  list starting operations. Try 'ops f7' for the next ones
  ops all              list all operations by input type
  Tab                  complete commands, program operations and folder names
  Argument 0 is start.cfg. Argument 1 is .txt. Programs start at ./.

Teach or change the tree
  N                    keep only programs that predict this count
  learn N              start a new search from one numeric answer
  z  or  learn "z"     teach a letter and get a new question
  "q"                  quote reserved commands such as q to use them as answers
  next                 try a different question without accepting a guess
  defer                keep this question for later without giving an answer
  deferred             list open questions
  revisit [N]          go back to a deferred question with the current programs
  history              show the answers used in the current search
  freeze               lock now, even if the programs disagree
  resume               keep the evidence and start another round of checks
  manual / auto        pause or resume automatic questions
  color on / off       change color output
  learn "0"            search from one text answer. Use double quotes for text.
  learn ["a","b"]      teach a list of strings. Use \\n for newline and \\0 for NUL.
  "a"                  keep only programs that predict that text
  Enter                confirm in auto mode, run when frozen, otherwise add a folder
  file notes/test.txt  add a file and any missing parent folders
  write a.txt "hello"  create or replace text in this example. Use \\n for a newline.
  dir notes/empty      add a folder
  world A.txt b/c.md empty/   replace the test tree with your own example
  empty                start with an empty folder and keep the learned rule
  mv OLD NEW           move or rename an entry in the temporary tree
  rm NAME              remove a file or subtree from this example only
  step                 explain the eight saved edits
  step N               load step 0 to 8 and clear custom edits
  ask                  load the full eight edits and clear custom edits
  undo                 undo an edit, answer or search
  new                  restore the starting example and saved count programs
  q                    quit
"""


class NoFit(ValueError):
    """The new answer contradicts all candidates and the search found no repair."""


@dataclass(frozen=True)
class Check:
    tested: int
    conflicts: int
    pending: int
    useful: int
    choice: practice.Folder | None


@dataclass(frozen=True)
class Round:
    step: int | practice.Folder
    additions: tuple
    codes: list
    state: tuple
    data: dict
    text_mode: bool = False
    observations: tuple = ()
    asked: tuple = ()
    proposals: int = 0
    labeled_trees: tuple = ()
    streak: int = 0
    frozen: bool = False
    deferred: tuple = ()
    check: Check | None = None
    path_search: bool = False

    @property
    def top(self):
        return self.state[0][0]

    @property
    def guess(self):
        return self.data['pred'][self.top]

    @property
    def active(self):
        return self.codes is not CODES

    @property
    def tree_key(self):
        # Ignore how an identical directory was constructed.
        return tuple(self.data['names'])

    @property
    def evidence_key(self):
        return self.tree_key,self.data['contents']

    @property
    def list_mode(self):
        return bool(self.observations and isinstance(self.observations[0][2],tuple))

    @property
    def sample_origin(self):
        if self.observations and self.observations[0][0] in samples.NAMES:
            return self.observations[0][0]
        return None

    def freeze(self):
        if not self.active:
            raise ValueError('Start teaching first, for example with z or learn 10.')
        return replace(self, frozen=True, check=None)

    def resume(self):
        if not self.frozen:
            raise ValueError('The program is already open for teaching.')
        return replace(self, frozen=False, streak=0, check=None)

    def scan(self, gate=False):
        """Look for predictive disagreement. Pending trees remain evidence of doubt."""
        blocked = {key for _,_,key in self.deferred}
        seen = set(self.labeled_trees)
        best = best_score = None
        conflicts = pending = useful = tested = 0
        base = self.labeled_trees[-1][0] if self.labeled_trees else self.tree_key
        if self.sample_origin:
            # A lesson about linked files needs questions that retain the links.
            bank = [(folder,()) for folder in samples.questions(self.sample_origin)]
            variants = []
        else:
            bank = [(folder,()) for folder in practice.QUESTIONS]
            if self.path_search:
                bank.extend((folder,()) for folder in practice.PATH_QUESTIONS)
            if self.list_mode:
                bank = [(folder,()) for folder in practice.LIST_QUESTIONS]+bank
            variants = [(folder,()) for folder in practice.variations(base)]
        outstanding = [(step,edits) for step,edits,_ in self.deferred]
        if gate:
            outstanding.extend((folder,()) for folder in self.asked)
        for batch in (bank,variants,outstanding):
            # Prefer an informative ordinary question before generating more.
            if not gate and best_score is not None and best_score[0] and best_score[1]:
                break
            for folder,edits in batch:
                if not gate and (folder in self.asked or folder==self.step):
                    continue
                trial = self.change(folder,edits)
                key = trial.evidence_key
                if key in seen:
                    continue
                seen.add(key)
                values = [trial.data['pred'][i] for i in self.state[0]]
                split = len(set(values))>1
                tested += 1
                useful += values[0] is not None
                conflicts += split
                if key in blocked:
                    pending += split
                    continue
                if key==self.evidence_key or (gate and not split):
                    continue
                score = practice.score(values,self.guess)
                # A real difference is more useful than another unanimous test.
                priority = (split, *score)
                if best_score is None or priority>best_score:
                    best_score,best = priority,folder
        return Check(tested,conflicts,pending,useful,best)

    def followup(self):
        if self.check and self.check.choice and not self.frozen and self.evidence_key in self.labeled_trees:
            folder = self.check.choice
        else:
            folder = self.scan().choice
        if folder is None:
            return None
        return replace(self.change(folder,()),asked=(*self.asked,folder),check=None)

    def defer(self):
        if not self.active or self.frozen:
            raise ValueError('Defer an open question while teaching.')
        if self.evidence_key in self.labeled_trees:
            raise ValueError('Already answered. Use next to get a new question.')
        if any(key==self.evidence_key for _,_,key in self.deferred):
            raise ValueError('Already deferred. Use revisit or edit the folder.')
        saved = (*self.deferred,(self.step,self.additions,self.evidence_key))
        parked = replace(self,deferred=saved,check=None)
        return parked.followup() or parked

    def revisit(self, number):
        if not 1 <= number <= len(self.deferred):
            raise ValueError('No such deferred question. Use deferred to list them.')
        step,edits,_ = self.deferred[number-1]
        return replace(self.change(step,edits),check=None)

    def assess(self):
        if self.streak<STOP_AFTER:
            return replace(self,check=None)
        check = self.scan(gate=True)
        return replace(self,check=check,frozen=bool(check.useful and not check.conflicts))

    def change(self, step, additions):
        return replace(self,step=step,additions=additions,data=example(step,additions,self.codes))

    def filter(self, answer):
        if self.frozen:
            raise ValueError('Program frozen. Use resume before giving an answer.')
        after = keep(self.state,self.data,answer)
        if self.active:
            if self.evidence_key in self.labeled_trees:
                index = self.labeled_trees.index(self.evidence_key)
                if self.observations[index][2] != answer:
                    raise ValueError('Two answers for the same tree. Use undo to change the earlier answer.')
                return self
            observations = (*self.observations, (self.step,self.additions,answer))
            trees = (*self.labeled_trees,self.evidence_key)
            pending = tuple(t for t in self.deferred if t[2]!=self.evidence_key)
            if not after[0]:
                return replace(self.search(observations), labeled_trees=trees,
                               deferred=pending,check=None)
            # Score the prediction shown BEFORE filtering. If it matched, the
            # first program is still first because keep() preserves order.
            streak = self.streak + 1 if self.guess == answer else 0
            return replace(self,state=after,observations=observations,proposals=0,
                           labeled_trees=trees, streak=streak, deferred=pending).assess()
        if after[0]:
            return replace(self,state=after)
        values = sorted(set(self.data['pred'][i] for i in self.state[0]) - {None})
        possible = ', '.join(display(y) for y in values[:12]) or 'none'
        if len(values)>12:
            possible += ', …'
        msg = f"No survivor predicts {display(answer)}. Available answers: {possible}."
        if answer in self.data['pred']:
            msg += ' Earlier answers excluded every match. Try undo.'
        elif self.codes is CODES:
            msg += ' The 107 programs already fit six earlier examples.'
        hint = f'learn {display(answer)}'
        if isinstance(answer,int):
            hint += f' for a number or learn "{answer}" for text'
        raise ValueError(msg + f"\nNo answer recorded. To search from this answer alone, use {hint}.")

    def learn(self, answer):
        if self.frozen:
            raise ValueError('Use new to start over or resume to continue teaching.')
        return replace(self.search(((self.step,self.additions,answer),)),
                       asked=(), labeled_trees=(self.evidence_key,),deferred=(),check=None)

    def search(self, observations):
        answers = [y for _,_,y in observations]
        is_text = isinstance(answers[0],str)
        path_search = False
        with ExitStack() as stack:
            disks = [stack.enter_context(fixture(s,a))[0] for s,a,_ in observations]
            if isinstance(answers[0],tuple):
                witness = stack.enter_context(fixture(practice.LIST_WITNESS))[0]
                codes,n = ui.search_lists(ex.vm,LIB,disks,answers,witness)
            elif is_text:
                witness = stack.enter_context(fixture(0))[0]
                codes,n = ui.search_text(ex.vm,LIB,disks,answers,witness)
                if not codes:
                    path_search = True
                    witnesses = [witness] + [stack.enter_context(fixture(w))[0]
                                             for w in practice.PATH_WITNESSES]
                    codes,extra = ui.search_paths(ex.vm,LIB,disks,answers,witnesses)
                    n += extra
            else:
                _, log = ex.beam(disks,[('I',a) for a in answers])
                codes,n = log['programs'],log['steps']
            if not codes:
                limit = ' (up to 10 operations for path rules)' if path_search else ''
                raise NoFit(f"No match found in {n:,} proposals{limit}. "
                            "Other programs may fit. Previous answers kept.")
            for disk,answer in zip(disks,answers):
                audit.require(all(ui.evaluate(ex.vm,disk,ex.vm.compile_words(LIB,c))[1]==answer
                                  for c in codes),'Search replay failed')
        data = example(self.step,self.additions,codes)
        state = (list(range(len(codes))), [])
        return replace(self,state=state,codes=codes,data=data,text_mode=is_text,
                       observations=observations,proposals=n,streak=0,frozen=False,
                       path_search=path_search)


def display(value):
    return 'no result' if value is None else ui.literal(value)


def quoted_text(value,limit=128):
    # Accept the short NUL escape but preserve literal backslashes.
    raw = re.sub(r'\\\\|\\0',lambda m:r'\u0000' if m[0]==r'\0' else m[0],value)
    try:
        result = json.loads(raw) if raw.startswith('"') else None
    except json.JSONDecodeError:
        result = None
    if not isinstance(result,str) or len(result)>limit or any(
            not c.isprintable() and c not in '\n\t\0' for c in result):
        raise ValueError(f'Use quoted text up to {limit} characters. Escapes include \\n, \\t and \\0.')
    return result


def parse_list(value):
    # Only string literals and commas are accepted. Also accept single-quoted
    # lists pasted from the older console, with an optional outer double quote.
    if value.startswith('"[') and value.endswith(']"'):
        value = value[1:-1]
    if len(value)>32768 or not value.endswith(']'):
        raise ValueError('Use a list of strings, for example ["a","b"].')
    rest = value[1:-1].strip()
    result = []
    while rest:
        match = re.match(r'''"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*' ''',rest,re.VERBOSE)
        if not match or len(result)>=128:
            raise ValueError('Use up to 128 quoted strings, for example ["a","b"].')
        token = match[0]
        if token.startswith("'"):
            body = re.sub(r'''\\.|"''', lambda m: {"\\'":"'", '"':r'\"'}.get(m[0],m[0]),token[1:-1])
            token = '"'+body+'"'
        result.append(quoted_text(token,1024))
        rest = rest[match.end():].lstrip()
        if rest and not rest.startswith(','):
            raise ValueError('Use commas between strings.')
        rest = rest[1:].lstrip()
    return tuple(result)


def parse_write(arg):
    match = re.fullmatch(r'("(?:[^"\\]|\\.)*"|\S+)\s+(.+)',arg)
    if not match:
        raise ValueError('Try write notes/file.txt "some text".')
    name,text = match.groups()
    if name.startswith('"'):
        name = quoted_text(name,512)
    return name,quoted_text(text,1024)


def parse_answer(value):
    if value.isdecimal():
        if len(value)>6:
            raise ValueError('Use a count up to six digits, or quote text digits.')
        return int(value)
    if value.startswith('[') or (value.startswith("\"['") and value.endswith(']"')):
        return parse_list(value)
    if value.startswith('"'):
        return quoted_text(value)
    if value and not value.startswith('"') and value.isprintable() and len(value)<=128:
        return value
    raise ValueError('Try learn 0 for a number or learn "0" for text.')


def initial():
    return Round(7, (), CODES, starting(), example(7))


def title(r):
    if isinstance(r.step,practice.Folder):
        if r.step in samples.NAMES:
            label = 'Sample  ·  '+samples.NAMES[r.step]
        elif r.step in r.asked:
            label = f"Test folder {r.asked.index(r.step)+1}"
            if r.step not in practice.QUESTIONS+practice.PATH_QUESTIONS+practice.LIST_QUESTIONS:
                label += '  ·  generated variation'
        else:
            label = 'Your folder'
    else:
        label = {0:'Original folder',7:'Starting folder',8:'With the extra empty folder'}.get(
            r.step,f"After {r.step} saved edits")
    return label+('  ·  edited by you' if r.additions else '')


def selected_name(r):
    """Identify the actual path read by a name projection, including nested files."""
    if not r.active:
        return None
    code = r.codes[r.top]
    if 'base' not in code:
        return practice.selected_name(code,r.data['names'])
    prefix = ex.vm.compile_words(LIB,code[:code.index('base')])
    with fixture(r.step,r.additions) as (disk,_,_):
        state = ui.evaluate(ex.vm,disk,prefix)
        if state is not None and state[0]=='P':
            return ui.relative_name(disk,state[1])
    return None


def show_tree(r):
    print()
    print(ui.ink('1;36',title(r)))
    structured = r.step in samples.NAMES or (r.sample_origin and r.step in r.asked)
    previews = dict(r.data['contents']) if structured else None
    print(ui.tree(r.data['names'],selected_name(r),previews))
    if structured:
        print(ui.ink('2','cat start.cfg  ·  files  ·  reset restores this folder  ·  home returns to the start'))
    elif r.list_mode or (r.additions and r.additions[-1][0]=='write'):
        show_files(r)


def show_files(r):
    files = sorted(r.data['contents'],key=lambda pair:pair[0].split('/'))
    print(ui.ink('1;36','Files in f7 order') if files else 'No files here.')
    for index,(name,value) in enumerate(files):
        print(ui.ink('2',f'  {index:>3}  ')+name.replace(' ','␠')+'  '+ui.ink('33',display(value)))


def show_contents(r,arg):
    # Use only the current example's snapshot, even for absolute paths or '..'.
    files = dict(r.data['contents'])
    paths = [path.removeprefix('./') for path in shlex.split(arg)]
    if not paths or any(name not in files for name in paths):
        raise ValueError("Choose a file in this tree. Type 'files' to list the names.")
    for name in paths:
        print(ui.ink('1;36',name))
        rows = files[name].splitlines()
        if not rows:
            print(ui.ink('2','  (empty file)'))
        for i,row in enumerate(rows,1):
            print(ui.ink('2',f'{i:>3}  ')+row.replace('\0',r'\0'))


def describe_fit(r):
    code = r.codes[r.top]
    name = selected_name(r)
    rule = practice.describe(code)
    raw = ' → '.join(code)
    print()
    if r.path_search and r.proposals:
        print(ui.ink('36',f'The six-step search missed. A deeper path search found a match ({r.proposals:,} proposals total).'))
    if r.list_mode and r.proposals:
        print(ui.ink('36',f'List search  ·  {r.proposals:,} proposals  ·  up to 64 matches kept'))
    print(ui.ink('1;35','My guess   ')+rule)
    if rule != raw:
        print(ui.ink('2','Program    ')+raw)
    if name is not None:
        print(ui.ink('2','Example    ')+ui.ink('33',display(name))+' → '+ui.ink('1;32',display(r.guess)))
    n = len(r.state[0])
    m = len(r.observations)
    print(ui.ink('2',f'{n} matching program{"s" if n!=1 else ""} from {m} answer{"s" if m!=1 else ""}'))


def show_freeze(r):
    automatic = r.check is not None
    reason = f'{r.streak} correct predictions in a row' if automatic else 'by request'
    code = r.codes[r.top]
    print()
    print(ui.ink('1;32',f'Frozen  ·  {reason}'))
    print(practice.describe(code))
    print(ui.ink('1;36','run ' + ' '.join(code)))
    if automatic:
        print(f'No disagreement on {r.check.tested} other trees tested. This is a provisional stop.')
    if r.deferred:
        print(f'Deferred questions: {len(r.deferred)}. Use resume and revisit to return.')
    n = len(r.state[0])-1
    if n:
        print(f'{n} other program{"s" if n!=1 else ""} still fit{"s" if n==1 else ""} your examples.')
    else:
        print('Only this program survived the limited search. Other rules may fit.')
    print('Use next to test it, resume to teach again, or new to start over.')


def status(r, auto=True):
    ids,rules = r.state
    if r.frozen:
        print(ui.ink('1;36','Frozen result  '+display(r.guess))+'   ·   run / trace / next / resume')
        if any(r.data['pred'][i]!=r.guess for i in ids):
            print(ui.ink('33','Other programs disagree here.')+' Use predict to compare them.')
        return
    if r.active:
        if r.guess is None:
            print(ui.ink('1;33','No prediction here.')+' Type an answer or try next.')
            return
        distinct = len(set(r.data['pred'][i] for i in ids if r.data['pred'][i] is not None))
        line = ui.ink('1;32','My prediction  '+display(r.guess))
        if distinct>1:
            line+=ui.ink('2',f'   ·   {distinct} different predictions')
        print(line)
        print(ui.ink('2',f'{r.streak} correct in a row  ·  freeze after {STOP_AFTER}+ if all tested cases agree'))
        if auto:
            print('Enter accepts it. Type a correction, '+ui.ink('1;36','defer')+' for later, or edit this folder.')
        else:
            print('Manual mode. Change the folder or use next.')
        return
    if len(ids)==len(r.codes):
        print(ui.ink('2','107 saved count programs   ·   programs all lists them   ·   trace shows each step'))
    else:
        print(ui.ink('2',f"Candidates {len(ids)}/{len(r.codes)}   ·   first #{r.top+1}  "+' → '.join(r.codes[r.top])))
    if len(ids)<len(r.codes):
        print('Possible example rules:', ' · '.join(LABELS[i] for i in rules) or 'none of the four')
    if len(rules)==1:
        num = len(set(VALID[rules[0]]).intersection(ids))
        print(f'{num} of {len(ids)} survivors passed all 24 saved checks for this rule.')


def show_history(r):
    if not r.observations:
        print('No personal examples yet.')
        return
    for i,(step,edits,value) in enumerate(r.observations,1):
        label = ('Starting folder' if step==7 else f'Saved step {step}') if isinstance(step,int) else ', '.join(step.paths)
        if step in samples.NAMES:
            label = 'sample '+samples.NAMES[step]
        elif r.sample_origin and step in r.asked:
            label = f'Test folder {r.asked.index(step)+1}'
        changes = ''.join(f' + {kind} {name}' for kind,name in edits)
        print(f'  {i}. {label}{changes}  →  {display(value)}')


def show_library(r,term=''):
    with fixture(r.step,r.additions) as (disk,_,_):
        print(*ui.catalog(ex.vm,LIB,disk,term),sep='\n')


def show_programs(r, term):
    if term=='library':
        return show_library(r)
    if not term or term in {op[2] for op in ui.saved(LIB)}:
        show_library(r,term)
    ids = r.state[0]
    if term not in ('','all'):
        ids = [i for i in ids if term.lower() in ' '.join(r.codes[i]).lower()]
    hint = f'    Try run #{ids[0]+1} or trace #{ids[0]+1}' if ids else ''
    print(ui.ink('1;36',f'Candidate programs ({len(ids)})')+ui.ink('2',hint))
    shown = ids if term=='all' else ids[:12 if term else 3]
    for i in shown:
        print(f"  #{i+1:<4} {' → '.join(r.codes[i])}")
    if not shown:
        print('No matching survivors.')
    if len(shown)<len(ids):
        print(f"Showing {len(shown)} of {len(ids)}. Use 'programs all' for every survivor.")


def inspect_round(r, cmd, arg):
    if cmd in ('?','help'):
        print(HELP)
    elif cmd=='history':
        show_history(r)
    elif cmd=='deferred':
        if not r.deferred:
            print('No deferred questions.')
        for i,(s,edits,key) in enumerate(r.deferred,1):
            trial = r.change(s,edits)
            votes = {trial.data['pred'][j] for j in r.state[0]}
            print(f'  {i}. {", ".join(key[0]) or "(empty)"}   ·   distinct results: {len(votes)}')
    elif cmd=='step' and not arg:
        print('The saved question uses eight edits. The starting folder has the first seven.')
        print('The eighth adds an empty folder. Use step 0 for the original or ask for all eight.')
        if isinstance(r.step,int):
            print('Saved edits applied:',r.step)
        else:
            print('This is a separate test folder.')
    elif cmd == 'library':
        show_library(r,arg)
    elif cmd == 'files':
        show_files(r)
    elif cmd == 'cat':
        show_contents(r,arg)
    elif cmd == 'samples':
        for name,description in samples.DESCRIPTIONS.items():
            print(ui.ink('1;36',f'  sample {name:<8}')+description)
        print('Use reset to discard edits, or home to return to the starting tree.')
    elif cmd == 'programs':
        show_programs(r,arg)
    elif cmd in ('run','trace'):
        words = ui.resolve(LIB,r.codes,r.state[0][0],arg)
        with fixture(r.step,r.additions) as (disk,_,_):
            lines,_ = ui.execute(ex.vm,LIB,disk,words,cmd=='trace')
            for line in lines:
                print(ui.ink('32',line) if cmd=='run' else line)
    elif cmd=='ops' and arg=='all':
        for kind,ops in LIB.items():
            print(ui.ink('1;36',ui.TYPES[kind])+'    '+'  '.join(op[2] for op in ops))
    elif cmd == 'ops':
        _, kind = ui.parse(LIB,arg)
        print(f"Next operations on {ui.TYPES[kind]} (argument 0 = start.cfg, argument 1 = .txt)")
        print('  '.join(x[2] for x in LIB[kind]))
    elif cmd=='counts':
        for label,value in zip(LABELS,r.data['counts']):
            print(f'  {label:<22} {value}')
    elif cmd=='predict':
        ids = r.state[0]
        votes = Counter(r.data['pred'][i] for i in ids)
        for value, n in votes.most_common():
            i = next(i for i in ids if r.data['pred'][i]==value)
            result = display(value)
            print(f"  {result:>9}  × {n:<3}   #{i+1:<4} {' → '.join(r.codes[i])}")
    else:
        return False
    return True


def change(r, cmd, arg):
    if cmd == 'learn':
        return r.learn(parse_answer(arg))
    if cmd=='sample':
        if arg and arg not in samples.SAMPLES:
            raise ValueError("Unknown sample. Type 'samples' to see the choices.")
        return r.change(samples.SAMPLES[arg or 'day'],())
    if cmd in ('home','reset'):
        if arg:
            raise ValueError(f"Type '{cmd}' alone.")
        return r.change(7 if cmd=='home' else r.step,())
    if cmd in ('ask','step'):
        if cmd=='step' and arg not in tuple('012345678'):
            raise ValueError('Use step 0 through step 8.')
        return r.change(8 if cmd=='ask' else int(arg), ())
    if cmd=='world':
        return r.change(practice.teacher_folder(arg),())
    if cmd=='empty' and not arg:
        return r.change(practice.Folder(()),())
    if cmd=='':
        if r.step==7 and not r.additions:
            return r.change(8,())
        cmd,arg = 'dir',f'empty{len(r.additions)+1}'
    if cmd in ('file','dir','mv','rm','write'):
        return r.change(r.step,r.additions+((cmd,arg),))
    raise ValueError("Use a count, 'run f7 count' or ? for help.")


def play():
    r, history = initial(), []
    auto = True
    tab = sys.stdin.isatty() and ui.enable_tab(LIB, lambda:(r.data['names'],r.state[0]))
    print(ui.ink('1;35','Teach a program')+'   '+ui.ink('2','Tab completes   ·   ? help   ·   q quit' if tab else '? help   ·   q quit'))
    print('Think of a rule. Type its answer, e.g. '+ui.ink('1;33','z')+' or '+ui.ink('1;33','learn 10')+'.')
    print('Bare numbers filter the saved counters. Quote text digits like "0".')
    print(ui.ink('1;36','programs')+'   browse functions and candidates   ·   library f7   ·   ops all   ·   files')
    print(ui.ink('1;36','sample day')+'   try linked files   ·   samples   ·   reset   ·   home to return')
    print('Design a test with '+ui.ink('1;36','world Alpha.txt notes/b.md empty/')+' or change this folder with file, dir, mv, rm.')
    print(ui.ink('36','folder/')+'   file   '+ui.ink('2','␠ space   ·   names sorted by character'))
    show_tree(r)
    status(r)
    while True:
        try:
            line = ui.strip_program_comment(input('Frozen › ' if r.frozen else 'Answer › ').strip())
        except (EOFError, KeyboardInterrupt):
            print()
            break
        cmd, _, arg = (line,'','') if line.startswith(('"','[')) else line.partition(' ')
        arg = arg.strip()
        if cmd in ('q','quit','exit'):
            break
        try:
            if r.frozen and not line:
                inspect_round(r,'run','')
                continue
            if cmd=='color':
                if arg not in ('on','off','auto'):
                    raise ValueError('Use color on, color off or color auto.')
                ui.COLOR = ui.color_enabled() if arg=='auto' else arg=='on'
                show_tree(r)
                status(r,auto)
                continue
            if cmd in ('auto','manual'):
                auto = cmd=='auto'
                print('Automatic questions on.' if auto else 'Manual mode. Use next for another question.')
                continue
            if cmd in ('tree','ls'):
                show_tree(r)
                status(r,auto)
                continue
            if inspect_round(r,cmd,arg):
                continue
            prior = r
            if cmd=='freeze':
                if not r.frozen:
                    r = r.freeze()
                    history.append(prior)
                show_freeze(r)
                continue
            elif cmd=='resume':
                r = r.resume()
                history.append(prior)
                print('Teaching resumed. Earlier answers kept.')
                if auto and r.evidence_key in r.labeled_trees:
                    trial = r.followup()
                    if trial is not None:
                        r = trial
                    else:
                        print('No unused test folders. Add a file or folder for a new prediction.')
                        continue
            elif cmd=='undo':
                if not history:
                    print('Nothing to undo.')
                    continue
                r = history.pop()
            elif cmd=='new':
                r,history = initial(),[]
            elif cmd=='defer':
                r = r.defer()
                history.append(prior)
                print(f'Deferred #{len(r.deferred)}. No answer recorded. Use revisit to return.')
                if r.evidence_key==prior.evidence_key:
                    print('No more questions available. Use revisit or world to design a test.')
                    continue
            elif cmd=='revisit':
                r = r.revisit(int(arg or '1'))
                history.append(prior)
                print('Revisiting with the current programs.')
            elif cmd=='next':
                if not r.active:
                    raise ValueError('Give an example first, such as z or learn 10.')
                trial = r.followup()
                if trial is None:
                    raise ValueError('No unused test folders. Try file or dir, or use new.')
                r = trial
                history.append(prior)
            else:
                if not line and auto and r.active:
                    if r.guess is None:
                        raise ValueError('No prediction to accept. Type the answer or use next.')
                    r = r.filter(r.guess)
                elif line.startswith(('"','[')) or line.isdecimal() or (
                        line and cmd not in ui.COMMANDS and not arg and len(line)==1):
                    value = line if r.text_mode and line.isdecimal() else parse_answer(line)
                    if isinstance(value,(str,tuple)) and not r.active:
                        r = r.learn(value)
                    elif r.active and type(value)!=type(r.observations[0][2]):
                        raise ValueError(f'Different answer type. Use learn {display(value)} to start a new search.')
                    else:
                        r = r.filter(value)
                else:
                    r = change(r,cmd,arg)
                if r is prior:
                    print('Already answered on this tree. Use next to test a different folder.')
                    continue
                if r!=prior:
                    history.append(prior)
                if r.active and (r.observations!=prior.observations or cmd=='learn'):
                    if prior.active and cmd!='learn':
                        if prior.guess==r.observations[-1][-1]:
                            print(ui.ink('32','Prediction confirmed.'))
                        else:
                            print(ui.ink('33','Corrected.')+' Keeping your earlier answers.')
                    if r.frozen:
                        show_freeze(r)
                        continue
                    describe_fit(r)
                    if r.check is not None:
                        if not r.check.useful:
                            print('No usable tests. Supply a folder with world or freeze by hand.')
                            continue
                        print(ui.ink('33',f'Still uncertain. The programs disagree on {r.check.conflicts} of {r.check.tested} other trees.'))
                        if r.check.pending:
                            print(f'Unresolved deferred questions: {r.check.pending}. Use revisit.')
                        if r.check.choice is None:
                            print('Use revisit, supply your own test with world, or freeze by hand.')
                            continue
                    if auto:
                        trial = r.followup()
                        if trial is not None:
                            r = trial
                        else:
                            print('No unused test folders. Add a file or folder to test another case.')
                            continue
            if cmd in ('new','undo','next','revisit','defer','sample','home','reset') or (r.step,r.additions)!=(prior.step,prior.additions):
                show_tree(r)
            status(r,auto)
        except NoFit as error:
            if cmd!='learn' and r.streak:
                r = replace(r,streak=0)
                print('The prediction missed. The streak is back to zero.')
            print(ui.ink('33',error))
        except ValueError as error:
            print(ui.ink('33',error))
        except OSError:
            print('This operation could not run on the temporary tree. Try another name.')


if __name__ == '__main__':
    play()
