"""Disjoint program structures on both generated data and real source windows."""
from shared import *
import sysconfig
from mine import normalize

FAMILIES={
    'sort_then_discard':('+a sort skip first','-a sort init last'),
    'two_filters_rank':('+a -b sort head','-a +b sort tail'),
    'field_then_two_conditions':('first +a -b count','last -a +b sort'),
    'word_selection_rank':('words +a sort head','words -a sort tail'),
    'field_case_after_filter':('+a first low uniq count','-a last up uniq sort'),
    'remove_ends_before_match':('skip init +a count','skip init -a sort'),
    'different_column_from_edge':('+a head last low','-a tail first up'),
    'sorted_field_interior':('first sort skip head','last sort init tail'),
    'two_filters_field_projection':('-a -b first uniq','-a -b last uniq'),
    'words_before_case':('words low +a uniq count','words up -a uniq sort'),
    'rank_before_counting_matches':('sort init +a count','sort skip -a count'),
    'repeat_before_change_case':('first uniq low uniq count','last uniq up uniq count')
}
DOMAINS=('generated','source')
ORDER=1009
FILES='fnmatch textwrap difflib glob shlex copy operator functools bisect graphlib weakref pprint'.split()

def patterns():
    seen={s for n in ('history','calibrate','promote','final') for _,s,_ in specs(n)}
    seen.update(s for _,s,_ in Q.patterns())
    remap=dict(first='left',last='right',skip='dropfirst',init='droplast',
               head='first',tail='last',up='upper',low='lower',uniq='unique',count='length')
    known={normalize(expand(prog))[0] for prog in load('training.json')['sources'].values()}
    for family,templates in FAMILIES.items():
        for pattern in templates:
            assert pattern not in seen
            seen.add(pattern)
            for i in range(3 if any(k[0] in '+-' for k in pattern.split()) else 1):
                ops=tuple(k[0]+str((i+'ab'.index(k[1]))%3) if k[0] in '+-' else k for k in pattern.split())
                raw=expand(('arg'+k[1],'has','keep' if k[0]=='+' else 'reject') if k[0] in '+-'
                           else (remap.get(k,k),) for k in ops)
                assert normalize(raw)[0] not in known
                yield family,pattern,ops

def source(name):
    assert name in FILES
    lines=(Path(sysconfig.get_path('stdlib'))/(name+'.py')).read_bytes().split(b'\n')
    return tuple(s+b'\n' for s in lines if all(32<=b<127 or b==9 for b in s))

def text_case(i,rng):
    rows=source(FILES[i])
    n=22+i
    k=rng.randrange(len(rows)-n+1)
    args=rng.sample([(b'e',b'a',b's'),(b'if',b'_',b'in'),(b'#',b':',b'.'),
                     (b'r',b'n',b't'),(b'=',b'(',b')'),(b'for',b'i',b'd')][i%6],3)
    return rows[k:k+n],tuple(args)

def make(j,domain):
    family,shape,code=list(patterns())[j]
    rng=random.Random(378121+997*j)
    generated=tuple(input_record(rng,n) for n in (9,12,14,17,19,23))
    samples=tuple(text_case(i,rng) for i in range(12))
    demos=generated if domain=='generated' else samples[:6]
    guards=tuple(guard_cases(rng,'final'))+tuple(Q.extra(641723+j))+tuple(stress_cases())+samples[6:]
    assert len(guards)==52 and not set(demos)&set(guards)
    return family,shape,code,demos,guards
