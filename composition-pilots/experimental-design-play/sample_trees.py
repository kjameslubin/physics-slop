"""Small text projects for the interactive tester. All edits use disposable copies."""
from pathlib import Path
from practice import Folder


def load(group, names):
    """Read only bundled example files. Commands never supply a host file path."""
    root = Path(__file__).resolve().parent / 'samples'
    paths = tuple(names.split())
    values = []
    for name in paths:
        path = root/group/name
        if path.resolve()!=path:
            raise ValueError('Sample files must be ordinary bundled files.')
        values.append(path.read_text(encoding='utf-8'))
    return Folder(paths,tuple(values))


def replace_file(folder,name,value):
    contents = list(folder.contents)
    contents[folder.paths.index(name)] = value
    return Folder(folder.paths,tuple(contents))


DAY = load('dispatch','''
    start.cfg routes/day.txt routes/night.txt routes/rush.txt
    orders/104.txt orders/208.txt orders/310.txt orders/417.txt archive/104.txt stock.csv
''')
LOGS = load('logs','''
    start.cfg runs/west.log runs/east.log runs/north.log archive/west.log codes.txt
''')
INBOX = load('inbox','''
    start.cfg mail/blue.txt mail/gold.txt mail/readme.md mail/late.txt.bak
    mail/spare.txt archive/blue.txt
''')

# Each pair of dispatch samples differs only in the config file.
SAMPLES = {
    'day': DAY,
    'night': replace_file(DAY,'start.cfg','routes/night.txt\n'),
    'rush': replace_file(DAY,'start.cfg','routes/rush.txt\n'),
    'logs': LOGS,
    'inbox': INBOX,
}
DESCRIPTIONS = {
    'day': 'A route lists three orders, with one repeat',
    'night': 'The same depot with a different route',
    'rush': 'Four orders in a different sequence',
    'logs': 'Event logs with retries, duplicates and times out of order',
    'inbox': 'A file list with a duplicate, a backup and a missing message',
}
NAMES = {folder:name for name,folder in SAMPLES.items()}


def questions(folder):
    """Vary the selected file and the order and number of its rows. No labels."""
    if folder==INBOX:
        targets = ('start.cfg',)
    elif folder==LOGS:
        targets = ('runs/west.log','runs/east.log','runs/north.log','archive/west.log')
    else:
        targets = ('routes/day.txt','routes/night.txt','routes/rush.txt')
    bases = [folder if folder==INBOX else replace_file(folder,'start.cfg',target+'\n')
             for target in targets]
    # Use the original files before edits when the split scores tie.
    yield from bases
    for target,base in zip(targets,bases):
        rows = base.contents[base.paths.index(target)].splitlines()
        for order in (rows[::-1],rows[:1],rows[1:]+rows[:1],rows+[rows[-1]]):
            if order!=rows:
                yield replace_file(base,target,'\n'.join(order)+'\n')
