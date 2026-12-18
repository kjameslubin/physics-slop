"""Exact finite program search. No shell, flag meanings, lesson or judge here."""
from collections import Counter
from dataclasses import dataclass
from itertools import product
from functools import lru_cache

KEYS = ('raw', 'strip', 'lower', 'strip+lower')
TESTS = ('equal', 'prefix', 'suffix', 'word', 'contains', 'within', 'all')
SENSES = ('keep', 'reject')
OUTPUTS = ('lines', 'first', 'last', 'sort', 'reverse', 'unique', 'count', 'bytes')


@dataclass(frozen=True)
class Request:
    flags: frozenset
    args: tuple
    data: tuple

    @classmethod
    def bind(cls, flags, args, files):
        if len(args) != 2:
            raise ValueError('Supply exactly two operands.')
        return cls(frozenset(flags),tuple(args),tuple(files.get(x) for x in args))


def records(text):
    return tuple(text.removesuffix('\n').split('\n')) if text else ()


def key(text, mode):
    if 'strip' in mode:
        text = text.strip()
    return text.lower() if 'lower' in mode else text


def relation(x, y, test):
    if test=='equal': return x==y
    if test=='prefix': return x.startswith(y)
    if test=='suffix': return x.endswith(y)
    if test=='word': return y in x.split()
    if test=='contains': return y in x
    if test=='within': return x in y
    if test=='all': return True
    raise ValueError(test)


def project(request, head):
    source, other, mode, test = head
    text = request.data[source]
    if text is None:
        return None
    y = key(request.args[other],mode)
    return tuple((line,relation(key(line,mode),y,test)) for line in records(text))


def choose(marked, sense):
    return tuple(line for line,hit in marked if hit==(sense=='keep'))


def emit(lines, action):
    """All programs predict stdout. A count and a single numeric line can tie."""
    if action=='first': lines = lines[:1]
    elif action=='last': lines = lines[-1:]
    elif action=='sort': lines = sorted(lines)
    elif action=='reverse': lines = reversed(lines)
    elif action=='unique': lines = dict.fromkeys(lines)
    elif action=='count': return str(len(lines))+'\n'
    elif action=='bytes': return str(sum(len(x.encode())+1 for x in lines))+'\n'
    elif action!='lines': raise ValueError(action)
    return ''.join(line+'\n' for line in lines)


@dataclass(frozen=True)
class Choice:
    default: str
    flag: str = ''
    alternative: str = ''

    def apply(self, flags):
        return self.alternative if self.flag and self.flag in flags else self.default

    def __str__(self):
        if not self.flag:
            return self.default
        return f'{self.default} (if -{self.flag} then {self.alternative})'


def options(values, flags):
    plain = [Choice(x) for x in values]
    branches = [Choice(x,f,y) for x,f,y in product(values,flags,values) if x!=y]
    return plain+branches


@dataclass(frozen=True)
class Program:
    source: int
    other: int
    key: Choice
    test: Choice
    sense: Choice
    output: Choice

    def steps(self, request):
        f = request.flags
        head = self.source,self.other,self.key.apply(f),self.test.apply(f)
        marked = project(request,head)
        sense,action = self.sense.apply(f),self.output.apply(f)
        selected = choose(marked,sense) if marked is not None else None
        result = emit(selected,action) if selected is not None else None
        return head,marked,sense,selected,action,result

    def predict(self, request):
        return self.steps(request)[-1]

    def describe(self):
        return (f'read operand {self.source+1}  ·  compare each line with operand {self.other+1}',
                f'keys   {self.key}    test    {self.test}',
                f'rows   {self.sense}    output  {self.output}')


def num_guards(parts):
    return sum(bool(c.flag) for c in parts if isinstance(c,Choice))


@dataclass(frozen=True)
class State:
    masks: dict
    count: int
    lead: Program


class Space:
    """One bit per program. Rows encode source, comparison operand, key and
    predicate. Columns encode selection and output. Intersections are exact.
    """
    def __init__(self, symbols):
        self.symbols = tuple(symbols)
        if len(self.symbols)!=3 or len(set(self.symbols))!=3:
            raise ValueError('Choose three distinct flag symbols.')
        def choices(values):
            return options(values,self.symbols)
        self.rows = sorted(product(range(2),range(2),choices(KEYS),choices(TESTS)),
                           key=num_guards)
        self.columns = sorted(product(choices(SENSES),choices(OUTPUTS)),key=num_guards)
        self.row_cost = tuple(map(num_guards,self.rows))
        self.col_cost = tuple(map(num_guards,self.columns))
        self.full = (1<<len(self.columns))-1
        self.initial = self._state(dict.fromkeys(range(len(self.rows)),self.full))

    def _state(self, masks):
        # Prefer fewer conditionals, then a fixed enumeration order.
        size, best, lead = 0, 99, None
        for ri,mask in masks.items():
            size += mask.bit_count()
            if self.row_cost[ri]>=best:
                continue
            ci = (mask & -mask).bit_length()-1
            cost = self.row_cost[ri]+self.col_cost[ci]
            if cost<best:
                best = cost
                lead = Program(*self.rows[ri],*self.columns[ci])
        return State(masks,size,lead)

    @lru_cache(maxsize=8)
    def _column_masks(self, flags):
        by_result = {}
        for j,(sense,action) in enumerate(self.columns):
            pair = sense.apply(flags),action.apply(flags)
            by_result[pair] = by_result.get(pair,0) | (1<<j)
        return by_result

    def _partitions(self, state, request):
        flags = request.flags
        if flags.difference(self.symbols):
            raise ValueError('Unknown flag.')
        action_masks = self._column_masks(flags)
        cache = {}
        for ri,live in state.masks.items():
            source,other,k,t = self.rows[ri]
            head = source,other,k.apply(flags),t.apply(flags)
            if head not in cache:
                marked = project(request,head)
                if marked is None:
                    cache[head] = {None:self.full}
                else:
                    groups = {}
                    for sense in SENSES:
                        selected = choose(marked,sense)
                        for action in OUTPUTS:
                            text = emit(selected,action)
                            groups[text] = groups.get(text,0) | action_masks[sense,action]
                    cache[head] = groups
            yield ri,live,cache[head]

    def fit(self, state, request, answer):
        if not isinstance(answer,str):
            raise ValueError('Expected stdout text.')
        masks = {}
        for ri,live,groups in self._partitions(state,request):
            keep = live & groups.get(answer,0)
            if keep:
                masks[ri] = keep
        return self._state(masks) if masks else None

    def votes(self, state, request):
        counts = Counter()
        for _,live,groups in self._partitions(state,request):
            for output,mask in groups.items():
                n = (live & mask).bit_count()
                if n:
                    counts[output] += n
        return counts
