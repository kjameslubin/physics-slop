"""Parse and complete the pilot's typed programs. No system commands."""
import re
import json
import os
import sys
from collections import deque

COMMANDS = ('run','trace','programs','library','ops','tree','predict','counts','file','dir',
            'sample','samples','home','reset','cat',
            'step','ask','undo','new','learn','help','quit','next','manual','auto','history','color',
            'freeze','resume','defer','deferred','revisit','world','empty','mv','rm','write','files')
TYPES = {'P':'path','PP':'paths','S':'text','SS':'strings','I':'number','B':'boolean',
         'IS':'indexed strings','OS':'optional strings'}
NUMBER = re.compile(r'#?([0-9]{1,6})')
TOKEN = re.compile(r'[^\s()]+(?:\([^()]*\))?')

# These labels describe the saved pilot functions. Always take the executable
# bodies, types and results from the active library.
SUMMARIES = {
    'f0':'Enter the folder named start.cfg',
    'f1':'Enter the folder named .txt',
    'f2':'List names in this folder',
    'f3':'Lines in start.cfg containing .txt',
    'f4':'Lines in .txt containing start.cfg',
    'f5':'Count lines in start.cfg containing .txt',
    'f6':'Count lines in .txt containing start.cfg',
    'f7':'List all files, including subfolders',
    'f8':'List files ending in .txt at any depth',
    'f9':'List files ending in start.cfg at any depth',
    'f10':'Enter nearest folder with a start.cfg file',
    'f11':'Enter nearest folder with a .txt file',
    'f12':'Resolve the path written in start.cfg',
    'f13':'Resolve the path written in .txt',
    'f14':'Find start.cfg above or here, follow its path',
    'f15':'Find .txt above or here, follow its path',
}


def saved(lib):
    calls = [op for ops in lib.values() for op in ops if op[3]=='call']
    return sorted(calls,key=lambda op:int(op[2][1:]))


def catalog(vm,lib,disk,term=''):
    calls = saved(lib)
    if term:
        calls = [op for op in calls if op[2]==term]
        if not calls:
            raise ValueError("Unknown function. Use 'library' to see all saved functions.")
    yield ink('1;36',f"{'Name':<6}{'Result here':<15}Saved function")
    for op in calls:
        _,kind,name,_,body = op
        state = step(vm,disk,('P',disk.start,disk.start),op)
        if state is not None and kind in ('PP','SS'):
            label = f'{len(state[1])} {TYPES[kind]}'
        else:
            label = present(disk,state)
        title = SUMMARIES.get(name,' → '.join(o[2] for o in body))
        yield ink('1;33',f'{name:<6}')+ink('2' if state is None else '32',f'{label:<15}')+title
        if term:
            yield '  '+TYPES[op[0]]+' → '+TYPES[kind]+'    '+' → '.join(o[2] for o in body)
            yield f'  Try   run {name}   ·   trace {name}   ·   ops {name}'
    if not term:
        yield ink('2','Use library f7 for its definition. Each function starts at ./.')


def strip_program_comment(line):
    """Permit commented examples without changing #IDs, file names or text answers."""
    if line.split(' ',1)[0] in ('run','trace','ops','library','programs'):
        return re.split(r'\s+#(?![0-9])',line,maxsplit=1)[0].rstrip()
    return line


def library(base):
    # This extension is local to the console. Keep the frozen vocabulary intact.
    lib = {t: list(ops) for t,ops in base.items()}
    lib['S'].append(('S','SS','chars','chars',()))
    for op in base['P']:
        if op[1]=='PP' and op[3]!='closure':
            lib['P'].append(('P','PP',f'orSelf({op[2]})','fallback',(op,)))
    for name in ('maxDepth','minDepth'):
        lib['PP'].append(('PP','P',name,'depth',()))
    lib['SS'].append(('SS','IS','enumerate','index',()))
    lib['IS'] = [('IS','OS','charAt','lookup',()),
                 ('IS','SS','take','slice',()), ('IS','SS','drop','slice',()),
                 ('IS','IS','increment','offset',(1,)), ('IS','IS','decrement','offset',(-1,))]
    lib['OS'] = [('OS','SS','compact','compact',())]
    for label,value in (('empty',''),('space',' '),('nul','\0')):
        lib['OS'].append(('OS','SS',f'fill({label})','fill',(value,)))
    return lib


def step(vm, disk, state, op):
    if state is None:
        return None
    if op[3]=='index':
        return 'IS',tuple(enumerate(state[1])),state[2]
    if op[3]=='offset':
        return 'IS',tuple((i+op[4][0],s) for i,s in state[1]),state[2]
    if op[3]=='lookup':
        return 'OS',tuple(s[i] if 0<=i<len(s) else None for i,s in state[1]),state[2]
    if op[3]=='slice':
        return 'SS',tuple(s[:max(0,i)] if op[2]=='take' else s[max(0,i):]
                          for i,s in state[1]),state[2]
    if op[3]=='compact':
        return 'SS',tuple(x for x in state[1] if x is not None),state[2]
    if op[3]=='fill':
        return 'SS',tuple(op[4][0] if x is None else x for x in state[1]),state[2]
    if op[3]=='chars':
        return 'SS',tuple(state[1]),state[2]
    if op[3]=='fallback':
        result = vm.step(disk,state,op[4][0])
        if result is None or result[1]:
            return result
        return 'PP',(state[1],),state[2]
    if op[3]=='depth':
        if not state[1]:
            return None
        pick = max if op[2]=='maxDepth' else min
        return 'P',pick(state[1],key=len),state[2]
    return vm.step(disk,state,op)


def evaluate(vm, disk, program):
    state = ('P',disk.start,disk.start)
    for op in program:
        state = step(vm,disk,state,op)
        if state is None:
            break
    return vm.visible(state,False)


def search_text(vm, lib, disks, answers, witness, limit=24000):
    """Search all labels jointly. Give direct projections from lists priority."""
    inputs = [*disks, witness]
    initial = tuple(('P',d.start,d.start) for d in inputs)
    seen = {initial}
    queue = deque([(initial,[])])
    proposed, fits = 0, []
    while queue:
        states, code = queue.popleft()
        for op in lib[states[0][0]]:
            if proposed >= limit:
                return sorted(fits,key=len),proposed
            if op[3] in ('depth','fallback','index'):
                continue  # Keep the original text search stable.
            if op[0]=='SS' and op[1]=='S':
                continue  # Already tried when we reached this list.
            if op[1] in ('B','I') or (len(code)==5 and op[1]!='S'):
                continue
            proposed += 1
            result = tuple(step(vm,d,s,op) for d,s in zip(inputs,states))
            if None in result[:-1]:
                continue
            path = code+[op[2]]
            if op[1]=='S' and all(s[1]==y for s,y in zip(result,answers)):
                fits.append(path)
            if len(path)<6 and result not in seen:
                seen.add(result)
                if op[1]=='SS':
                    # Try every list-to-text projection immediately. Preserve the
                    # full expression and charge one proposal for every trial.
                    for take in lib['SS']:
                        if take[1]!='S' or proposed>=limit:
                            continue
                        proposed += 1
                        projected = tuple(step(vm,d,s,take) for d,s in zip(inputs,result))
                        if None in projected[:-1]:
                            continue
                        new_path = path+[take[2]]
                        if all(s[1]==y for s,y in zip(projected,answers)):
                            fits.append(new_path)
                        if len(new_path)<6 and projected not in seen:
                            seen.add(projected)
                            queue.append((projected,new_path))
                queue.append((result,path))
    return sorted(fits,key=len),proposed


def search_lists(vm, lib, disks, answers, witness, limit=24000, depth=6):
    """Enumerate typed expressions that return lists. No target-specific prefixes."""
    inputs = [*disks,witness]
    start = tuple(('P',d.start,d.start) for d in inputs)
    # Round-robin across value types so a long list of filters cannot crowd
    # out shorter sequences of operations on other types.
    queues = {kind:deque() for kind in lib}
    queues['P'].append((start,[]))
    ready, seen = deque(['P']), {start:0}
    fits, cost = [], 0
    # Shortest number of operations from each type to a list of strings.
    distance = {'SS':0}
    for _ in range(len(lib)):
        for kind,ops in lib.items():
            for _,dst,*_ in ops:
                if dst in distance:
                    distance[kind] = min(distance.get(kind,len(lib)),1+distance[dst])
    while ready and cost<limit:
        kind = ready.popleft()
        states,code = queues[kind].popleft()
        if queues[kind]:
            ready.append(kind)
        for op in lib[kind]:
            if cost>=limit:
                break
            if len(code)+1+distance.get(op[1],depth)>depth:
                continue
            cost += 1
            out = tuple(step(vm,d,s,op) for d,s in zip(inputs,states))
            if None in out[:-1]:
                continue
            path = code+[op[2]]
            if op[1]=='SS' and all(s[1]==y for s,y in zip(out,answers)):
                fits.append(path)
            if len(path)<seen.get(out,depth):
                seen[out] = len(path)
                if not queues[op[1]]:
                    ready.append(op[1])
                queues[op[1]].append((out,path))
    return sorted(fits,key=len)[:64],cost


def search_paths(vm, lib, disks, answers, witnesses, limit=24000, depth=10):
    """Search path navigation and text extraction separately after a fast miss.

    Keep paths and lists of paths in the queue. Try text projections immediately
    at each path, before discarding longer routes. Witnesses have no labels.
    """
    inputs = [*disks,*witnesses]
    start = tuple(('P',d.start,d.start) for d in inputs)
    queue = deque([(start,[])])
    seen = {start}
    fits = []
    cost = 0
    def allowed(op):
        src,dst,name,form,body = op
        if src=='P':
            return dst=='PP' and (form!='closure' or body[1]=='PP')
        return dst=='P' or (dst=='PP' and
               (form=='filter' or name in ('sort','reverse','unique')))
    navigation = {t:[op for op in lib[t] if allowed(op)] for t in ('P','PP')}
    # Keep the simpler predicate when two filters produce identical lists.
    navigation['PP'].sort(key=lambda op: len(op[4]) if op[3]=='filter' else 0)
    reads = [op for op in lib['P'] if op[1]=='S' and op[3]=='one']
    splits = [op for op in lib['S'] if op[1]=='SS' and op[3]!='closure']
    selects = [op for op in lib['SS'] if op[1]=='S']

    def apply(states,op):
        nonlocal cost
        if cost>=limit:
            return None
        cost += 1
        out = tuple(step(vm,d,s,op) for d,s in zip(inputs,states))
        return None if None in out[:len(disks)] else out

    def matches(states):
        return states and all(s[1]==y for s,y in zip(states,answers))

    while queue and cost<limit:
        states,path = queue.popleft()
        kind = states[0][0]
        if kind=='P':
            # Only the labeled inputs are required to verify a final output.
            for read in reads:
                values = apply(states[:len(disks)],read)
                if not values:
                    continue
                if matches(values):
                    fits.append(path+[read[2]])
                if len(path)+3>depth:
                    continue
                for split in splits:
                    parts = apply(values,split)
                    if not parts or any(y not in s[1] for y,s in zip(answers,parts)):
                        continue
                    for select in selects:
                        if matches(apply(parts,select)):
                            fits.append(path+[read[2],split[2],select[2]])
        for op in navigation[kind]:
            # Reserve enough steps to end on a path and read a string.
            if len(path)+1+(1 if op[1]=='P' else 2)>depth:
                continue
            result = apply(states,op)
            if result and result not in seen:
                seen.add(result)
                queue.append((result,path+[op[2]]))
    return sorted(fits,key=len),cost


def clean(text):
    return ' '.join(text.replace('|>', ' ').replace('→', ' ').replace('|', ' ').split())


def parse(lib, text):
    """Only accept whole operation names from the real VM at the current type."""
    kind = 'P'
    program = []
    text = clean(text)
    while text:
        match = TOKEN.match(text)
        name = match[0] if match else ''
        choices = {op[2]:op for op in lib[kind]}
        if name not in choices or (len(name)<len(text) and text[len(name)]!=' '):
            path = ' '.join(['ops', *(op[2] for op in program)])
            raise ValueError(f"Cannot use {text!r} on {TYPES[kind]}. Try '{path}'.")
        op = choices[name]
        program.append(op)
        if len(program)>32:
            raise ValueError('Use at most 32 operations per run.')
        kind = op[1]
        text = text[len(name):].strip()
    return tuple(program),kind


def resolve(lib, codes, first, text):
    if not text:
        return codes[first]
    m = NUMBER.fullmatch(text)
    if m:
        n = int(m[1])
        if not 1 <= n <= len(codes):
            raise ValueError(f'Choose a program from 1 to {len(codes)}.')
        return codes[n-1]
    program, _ = parse(lib, text)
    if not program:
        raise ValueError('Supply a program, for example run f7 count.')
    return [op[2] for op in program]


def color_enabled():
    return sys.stdout.isatty() and os.getenv("TERM") != "dumb" and not os.getenv("NO_COLOR")


COLOR = color_enabled()


def ink(style, text):
    return f'\033[{style}m{text}\033[0m' if COLOR else str(text)


def tree(names, highlight=None, previews=None):
    nodes = {}
    for path in names:
        parent = nodes
        for part in path.rstrip('/').split('/')[:-1]:
            parent = parent.setdefault(part, {})
        leaf = path.rstrip('/').split('/')[-1]
        parent.setdefault(leaf, {} if path.endswith('/') else None)

    def branches(node, prefix, parents=()):
        for index, (name, children) in enumerate(sorted(node.items())):
            last = index == len(node)-1
            stem = prefix + ('└── ' if last else '├── ')
            display = name.replace(' ', '␠')
            relative = '/'.join((*parents,name))
            selected = highlight == relative
            if children is not None:
                display += '/'
            line = ink('2',stem) + ink('1;33' if selected else '1;36' if children is not None else '0',display)
            if children == {}:
                line += ink('2','  (empty)')
            if selected:
                line += ink('33','  ← selected')
            if previews is not None and children is None:
                value = previews[relative]
                brief = ' · '.join(value.splitlines()).replace('\0',r'\0').replace('\t',r'\t')
                if len(brief)>54:
                    brief = brief[:53]+'…'
                line += '  '+ink('2',brief or '(empty file)')
            yield line
            if children is not None:
                yield from branches(children, prefix+('    ' if last else '│   '), (*parents,name))
    return '\n'.join([ink('1;36','./')+'  (current folder)', *branches(nodes, '')])


def relative_name(disk, key):
    # A raw name (including any spaces), relative to the visible directory.
    return os.path.relpath('/'.join(key) or '.', '/'.join(disk.start) or '.')


def literal(value):
    """Use readable escapes in copyable answers, even for embedded NUL."""
    raw = json.dumps(value,ensure_ascii=False)
    return re.sub(r'\\\\|\\u0000',lambda m:r'\0' if m[0]==r'\u0000' else m[0],raw)


def present(disk, state):
    if state is None:
        return 'no result'
    kind, value, _ = state
    def path(key):
        # Show paths relative to the visible directory, even after a cd.
        label = relative_name(disk,key)
        if disk.observe('kind',key)=='d':
            label+='/'
        return label.replace(' ', '␠')
    if kind=='PP':
        return '[' + ', '.join(path(item) for item in value) + ']'
    if kind == 'P':
        return path(value)
    return literal(value)


def execute(vm, lib, disk, words, trace=False):
    program = vm.compile_words(lib, words)
    lines = []
    state = ('P',disk.start,disk.start)
    def visit(op, depth):
        nonlocal state
        indent = '  ' * depth
        if trace and op[3]=='call':
            lines.append(indent + op[2] + ' expands to')
            for child in op[4]:
                visit(child, depth+1)
                if state is None:
                    break
        else:
            state = step(vm,disk,state,op)
            if trace or state is None:
                lines.append(indent+op[2]+'  →  '+present(disk,state))
    for op in program:
        visit(op,0)
        if state is None:
            break
    if not trace and state is not None:
        lines.append(' → '.join(words)+'  =  '+present(disk,state))
    return lines, state


def completions(lib, before, fragment, names, ids):
    """Complete the word under the cursor, including partial filter bodies."""
    if not before.strip():
        return [cmd for cmd in COMMANDS if cmd.startswith(fragment)]
    line = before.lstrip()
    cmd = line.split()[0]
    rest = line[len(cmd):].lstrip()
    if cmd=='sample':
        from sample_trees import SAMPLES
        return [name for name in SAMPLES if not rest and name.startswith(fragment)]
    if cmd=='cat':
        return [p for p in names if not p.endswith('/') and p.startswith(fragment) and ' ' not in p]
    if cmd in ('rm','mv'):
        if cmd=='mv' and rest:
            return [p for p in names if p.endswith('/') and p.startswith(fragment)]
        return [p for p in names if p.startswith(fragment) and ' ' not in p]
    if cmd in ('file','dir'):
        return [p[len(rest):] for p in names if p.endswith('/') and p.startswith(rest+fragment)]
    if cmd=='write' and not rest:
        return [p for p in names if not p.endswith('/') and p.startswith(fragment) and ' ' not in p]
    if cmd == 'step':
        return [str(i) for i in range(9) if str(i).startswith(fragment)]
    if cmd == 'library':
        return [o[2] for o in saved(lib) if not rest and o[2].startswith(fragment)]
    if cmd == 'programs':
        return [s for s in ('all','library',*(o[2] for o in lib['P'])) if s.startswith(fragment)]
    if cmd not in ('run','trace','ops'):
        return []
    if cmd != 'ops' and not rest and fragment.startswith(('#','0','1','2','3','4','5','6','7','8','9')):
        prefix = '#' if fragment.startswith('#') else ''
        return [prefix+str(i+1) for i in ids if (prefix+str(i+1)).startswith(fragment)]
    partial = ''
    if rest.rfind('(')>rest.rfind(')'):
        index = rest.rfind(' ',0,rest.rfind('('))+1
        partial = rest[index:]
        rest = rest[:index]
    try:
        _, kind = parse(lib, rest)
    except ValueError:
        return []
    matches = [op[2][len(partial):] for op in lib[kind] if op[2].startswith(partial+fragment)]
    if cmd=='ops' and not rest and 'all'.startswith(fragment):
        matches.append('all')
    return sorted(matches)


def enable_tab(lib, context):
    try:
        import readline
    except ImportError:
        return False
    matches = []
    def complete(text, index):
        if index==0:
            before = readline.get_line_buffer()[:readline.get_begidx()]
            matches[:] = completions(lib,before,text,*context())
            if len(matches)==1 and not matches[0].endswith('/'):
                matches[0]+=' '
        return matches[index] if index<len(matches) else None
    readline.set_completer_delims(' \t')
    readline.set_completer(complete)
    editline = getattr(readline,'backend','')=='editline' or 'libedit' in (readline.__doc__ or '')
    readline.parse_and_bind('bind ^I rl_complete' if editline else 'tab: complete')
    return True
