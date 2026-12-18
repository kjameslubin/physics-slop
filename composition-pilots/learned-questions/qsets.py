"""Only the evaluator sees target programs or verification inputs."""
from core import *
from suites import specs, guard_cases, oracle, unix, Task

SPLIT={
    'reverse_distinct_fields':('first +a uniq reverse','last -a uniq reverse'),
    'word_frequencies':('words +a count','words -a count'),
    'discard_after_selection':('+a skip count','-a init count'),
    'field_from_extreme_row':('+a sort head last','-a sort tail first'),
    'normalize_field_then_filter':('first low +a uniq','last up -a uniq count'),
    'two_scopes':('+a last -b uniq','-a first +b count'),
    'inspect_only_an_end':('head +a first','tail -a last'),
    'words_from_selected_rows':('+a words sort uniq','-a words uniq count'),
    'change_case_between_filters':('+a low -b count','-a up +b sort'),
    'discard_distinct_field':('+a first uniq skip','-a last uniq init')
}
SEEDS=(892631,892632,892633)
ORDER=1009

def patterns():
    seen={s for k in ('history','calibrate','promote','final') for _,s,_ in specs(k)}
    for family,pair in SPLIT.items():
        for shape in pair:
            assert shape not in seen
            seen.add(shape)
            for i in range(3):
                code=tuple(op[0]+str((i+'abc'.index(op[1]))%3) if op[0] in '+-' else op
                           for op in shape.split())
                yield family,shape,code

def extra(seed):
    # The review's two boundary cases, plus an independent short-string generator.
    args=(b'ax',b'by',b'cz')
    yield (b'ax by cz\n',),args
    yield (b'ax by cz\n',b'ink gray\n',b'ax by cz end\n'),args
    rng=random.Random(seed)
    for k,n in enumerate([1,2,3,4,5,6,7,8,9,10,12,17]):
        args=rng.sample(['a','b','c'],3)
        if k%3==1:args=[a.upper() for a in args]
        if k%3==2:args=[a+'d' for a in args]
        rows=[]
        for _ in range(n):
            def word():
                s=''.join(rng.choices('abcd',k=rng.randint(1,5)))
                return s.upper() if rng.random()<.26 else s
            text=rng.choice([' ','  ','\t']).join(word() for _ in range(rng.randint(0,4)))
            text=rng.choice(['','',' '])+text+rng.choice(['','','\t'])
            rows.append((text+'\n').encode() if not rows or rng.random()>.23 else rng.choice(rows))
        yield tuple(rows),tuple(a.encode() for a in args)

def task(seed,j):
    family,shape,code=list(patterns())[j]
    rng=random.Random(seed*1000+j)
    demos=tuple(input_record(rng,n) for n in (9,12,14,17,19,23))
    checks=tuple(guard_cases(rng,'final'))+tuple(extra(seed*1000+400+j))
    assert len(checks)==34 and not set(demos)&set(checks)
    target=lambda cases:tuple(oracle(*c,code) for c in cases)
    return Task(f'{seed}.{j:02d}',family,shape,code,demos,target(demos),checks,target(checks))

def review_case():
    # Import just the review's contrast function via its ordinary module.
    sys.path.insert(0,str(REVIEW))
    from probe import contrast
    return contrast()
