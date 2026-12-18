"""Explicit teacher-side checks. The learner never receives any of these labels."""
from itertools import combinations
import subprocess

# Eight new content / pattern pairs. They are absent from the teaching session.
# Each is crossed with all subsets. Flag order and grouping vary by input.
CASES = (
    ('sun', 'sun\nmoon\nSun\nsunset\nmoon\nsun\n'),
    ('BOX', 'box\nunBOXed\nBox\nBOX left\nBox BOX\ntin\n'),
    (' ok ', 'ok\nx ok y\nOK\n OK \n ok \nend\n'),
    ('r', 'rRr\nR\nr\nrr\n'),
    ('absent', 'wind\nwater\nfire\n'),
    ('cat', ''),
    ('tap', '\nTap\nTAP tap\npitstop\ntap\ntap\n\n'),
    ('A', 'a\nAA\nxAx\nxAx\nA\n'),
)


def reference(flags,pattern,text):
    # A fixed, local executable reads supplied stdin only. No shell or user paths.
    result = subprocess.run(['/usr/bin/grep','-F',*flags,'-e',pattern],
                            input=text.encode('ascii'),capture_output=True,
                            env={'LC_ALL':'C'},timeout=3)
    if result.returncode not in (0,1):
        raise RuntimeError('The local grep reference did not run successfully.')
    return result.stdout.decode('ascii')


def cases():
    for i,(pattern,text) in enumerate(CASES):
        filename = f'unseen-{i}.txt'
        for size in range(4):
            for flags in combinations('civ',size):
                order = flags[::-1] if i%2 else flags
                tokens = ['-'+ch for ch in order] if i%4<2 else (['-'+''.join(order)] if order else [])
                yield (tokens,pattern,filename,text)


def exam(parse, states):
    # Score a copy of every checkpoint, with the same CLI parser used for teaching.
    rows = [[0]*4 for state in states]
    totals = [0]*4
    misses = []
    for tokens,pattern,filename,text in cases():
        request = parse([*tokens,pattern,filename],{filename:text})
        reference_text = reference(tokens,pattern,text)
        k = sum(len(t)-1 for t in tokens)
        totals[k] += 1
        for row,state in zip(rows,states):
            actual = state.lead.predict(request)
            row[k] += int(actual==reference_text)
        if actual!=reference_text:
            misses.append((tokens,pattern,filename,text,actual,reference_text))
    return rows,totals,misses
