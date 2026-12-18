"""Small local questions for interactive use, separate from the saved evaluation."""
from dataclasses import dataclass
from collections import Counter
import shlex


def path_parts(name):
    parts = name.split('/')
    if (len(parts)>6 or any(not x.isprintable() or x.strip() in ('','.','..')
                            or len(x.encode())>80 or chr(92) in x for x in parts)):
        raise ValueError('Use a short relative name such as notes/test.txt.')
    return parts


@dataclass(frozen=True)
class Folder:
    paths: tuple
    contents: tuple = ()

    def __post_init__(self):
        for path in self.paths:
            path_parts(path.removesuffix('/'))
        if self.contents and (len(self.paths)!=len(self.contents) or
                              any(p.endswith('/') for p in self.paths)):
            raise ValueError('Supply one text value per file.')


def teacher_folder(arg):
    """Parse names only. There is no shell or access to an external directory."""
    names = shlex.split(arg)
    if not names:
        raise ValueError('Try world Apple.txt notes/a.md empty/ or use empty.')
    if len(names)>128 or len(set(names))!=len(names):
        raise ValueError('Give at most 128 distinct names.')
    files = {p for p in names if not p.endswith('/')}
    directories = set()
    for name in names:
        parts = path_parts(name.removesuffix('/'))
        directories.update('/'.join(parts[:i]) for i in range(1,len(parts)))
        if name.endswith('/'):
            directories.add(name[:-1])
    if files & directories:
        raise ValueError('A file cannot also be a directory.')
    return Folder(tuple(names))


def variations(names):
    """Vary the last labeled tree. No answers or candidate code are used here."""
    files = [s for s in names if not s.endswith('/')]
    roots = sorted({s.split('/')[0] for s in names})
    def titled(path):
        return '/'.join(part[:1].upper()+part[1:] for part in path.split('/'))
    if roots and len({titled(r) for r in roots})==len(roots):
        changed = tuple(titled(s) for s in names)
        if all(len(component.encode())<=80 for p in changed for component in p.split('/')):
            yield Folder(changed)
    if files:
        leaf = files[0].split('/')[-1]
        if leaf.casefold() not in ('copy','vacant'):
            yield Folder((leaf, 'copy/'+leaf, 'vacant/'))
        yield Folder(('outer/inner/'+leaf, 'outer/notes.txt.bak', 'draft.TXT'))
        yield Folder((leaf,))
    yield Folder(('Archive/', 'Brief.txt', 'Desk/Brief.txt', 'Report.TXT'))
    yield Folder(('A.txt.old','B.txt ', 'C.txt','D.txt/part.md'))
    yield Folder(('docs/readme','list.txt','new/','notes/','temp/'))
    yield Folder(('empty/',))
    yield Folder(())


# Distinct file contents keep order-sensitive operations apart in list search.
LIST_WITNESS = Folder(('A.ini','log/one.txt','log/two','notes.md','z.txt'),
                      ('five','Orange\npear','', 'a b', '012345'))

# No answers are stored with these questions.
LIST_QUESTIONS = (
    Folder(('a.txt','book/b.md','c.csv','d.txt'),('Red','blue','x','mint')),
    Folder(('bird.txt','leaf/fern','log.ini'),('finch','UP','\nOK')),
    Folder(('list/a','list/b.txt','list/c.txt','zero'),('','a\n','GOLD','')),
    Folder(('p','q','r','s','t','u'),('1','23','456','7890','abcde','world!')),
)

# Unlabeled examples for identifying distinct intermediate states during
# navigation. Include depth ties, empty subtrees and an initial regular file.
PATH_WITNESSES = (
    Folder(('box/a.txt','box/sub/d.csv','box/sub/y.py','box/z/extra/nest/','outer/')),
    Folder(('README.md','docs/one.rs','docs/sub/alpha.cpp','docs/sub/map.ts','notes/')),
)

# Hand-written possibilities. Only program outputs decide which one to ask.
PATH_QUESTIONS = (
    Folder(('archive/apple.txt','archive/zoo/bird.md','beta/paper.rst')),
    Folder(('almanac.csv','books/front/fern.rs','books/front/palm.py','books/note.txt')),
    Folder(('cart/fruit.log','cart/spare/deep/','shed/tin.csv')),
    Folder(('den/fox.md','den/owl.csv','den/rabbit.txt','wood/')),
    Folder(('gate/one/','gate/two/','hill/lake.png')),
)

QUESTIONS = tuple(Folder(row) for row in (
    ('apricot.md','garden/poppy.txt','garden/rose.txt','note.txt','willow/acorn.md'),
    ('birch/','fern.md','moss/ivy.txt','river.txt'),
    ('Archive/new.txt','album/notes.md','draft.txt','index.md','tea.TXT'),
    ('lake.txt','map.txt','sky/','tree/map.txt','tree/sun.txt','wood.txt'),
    ('Orchid.md','fern/leaf.md','fern/pond.txt','mint.txt'),
    ('copper.txt','linen/','plum.txt','quartz/iris/fig.txt','reed.log'),
    ('delta/','pearl/one.md','pearl/two.md','stone/three.md'),
    ('Elm.txt','cave/moss.pdf','cave/pool.txt','lime.md','sun.md','yard/'),
    ('cabin/beach.txt','hill.txt','pond/','sand.txt','vine/ice.md'),
    ('brass/ivy.txt','cello.svg','drum.txt','oboe.wav'),
    ('lemon.txt','lime.TXT','pear/','tangerine.txt','vanilla.log'),
    ('0notes.md','first/','oak/a.txt','oak/b.txt','pine/','rain.txt','tree/leaf.txt'),
))


def score(values, previous):
    """Prefer a usable lead prediction, then a split, then a change of answer."""
    sizes = Counter(values)
    pairs = (len(values)**2 - sum(n*n for n in sizes.values()))//2
    return (values[0] is not None,pairs,values[0] != previous,-sizes[None])


def describe(words):
    """Explain common paths from the actual operations. Fall back to literal steps."""
    path = tuple(words)
    if path==('f14','base','chars','last'):
        return 'Take the last character of the folder name from start.cfg in the surrounding project.'
    if path[-3:]==('base','chars','last'):
        for prefix,what in ((('entries','first'),'entry'),
                            (('entries','filter(dir)','first'),'folder')):
            if path[:len(prefix)]!=prefix:
                continue
            inner = path[len(prefix):-3]
            start = f'Start at the first {what}. '
            if inner==('orSelf(f7)','maxDepth'):
                return start+'Take the last character of the deepest file name. Use the first file in a tie. If there are no files, use the starting name.'
            if inner in (('closure(entries)','last'), ('closure(entries)','maxDepth')):
                tie = 'last' if inner[-1]=='last' else 'first'
                return start+f'Take the last character of the deepest name, including folders. Use the {tie} name in a tie.'
    nouns = {
        ('f2',):'the names in this folder',
        ('entries',):'the entries in this folder',
        ('entries','filter(dir)'):'the folders at the top level',
        ('entries','filter(file)'):'the files at the top level',
        ('f2','filter(resolve file)'):'the files at the top level',
        ('f2','filter(resolve dir)'):'the folders at the top level',
        ('f7',):'all files, including those in subfolders',
        ('f8',):'all .txt files, including those in subfolders',
        ('f9',):'all files whose names end in start.cfg',
    }
    if path[-1]=='count' and path[:-1] in nouns:
        return 'Count '+nouns[path[:-1]]+'.'
    if path[0]=='f2':
        nouns = {'filter(resolve dir)':'folder name','filter(resolve file)':'file name'}
        item = nouns.get(path[1] if len(path)>1 else '', 'name')
        tail = path[1 if item=='name' else 2:]
        if tail and tail[0] in ('first','last'):
            name = 'the '+tail[0]+' '+item+' in this folder'
            if len(tail)==1:
                return 'Return '+name+'.'
            if tail[1:] in (('chars','first'),('chars','last')):
                return 'Take the '+tail[-1]+' character of '+name+'.'
    return ' → '.join(words)


def selected_name(words, names):
    if words[0]!='f2' or len(words)<2:
        return None
    roots = [p for p in names if '/' not in p.rstrip('/')]
    rest = words[1:]
    if rest[0] in ('filter(resolve dir)','filter(resolve file)'):
        roots = [p for p in roots if p.endswith('/')==(rest[0]=='filter(resolve dir)')]
        rest = rest[1:]
    if roots and rest and rest[0] in ('first','last'):
        return sorted(p.rstrip('/') for p in roots)[0 if rest[0]=='first' else -1]
    return None
