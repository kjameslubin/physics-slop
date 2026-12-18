"""The public actions are queries on ASCII strings and zero-based cursor offsets."""
import json
import math
from pathlib import Path
import random
import shutil
import subprocess
import tempfile
import numpy as np

ROOT = Path(__file__).resolve().parent
N_PRIOR = 10
N_TEST = 20
BUDGET = 8


def query(states, *, prior=False, targets=None):
    """With targets, return exactly one answer per input. Otherwise grade a batch."""
    ids = list(range(N_PRIOR if prior else N_TEST))
    if targets is not None:
        assert not prior and len(targets) == len(states)
        assert all(0 <= i < N_TEST for i in targets)
        ids = []
    payload = []
    for i, (text, pos) in enumerate(states):
        if not (0 <= pos <= len(text) <= 512 and all(
                c in '\t\n' or 32 <= ord(c) <= 126 for c in text)):
            raise ValueError('Use a valid offset and up to 512 ASCII characters.')
        payload.append([text, int(pos)] + ([] if ids else [int(targets[i])]))
    program = shutil.which('emacs')
    if not program:
        raise RuntimeError('GNU Emacs is required.')
    with tempfile.TemporaryDirectory() as home:
        result = subprocess.run([program, '-Q', '--batch', '--load', str(ROOT / 'teacher.el')],
            cwd=home, env={'HOME': home, 'LC_ALL': 'C', 'PATH': '/usr/bin:/bin'}, text=True,
            input=json.dumps(['prior' if prior else 'hidden', ids, payload])+'\n',
            capture_output=True, timeout=60)
    if result.returncode:
        raise RuntimeError(result.stderr[-850:])
    values = np.fromstring(result.stdout, dtype=int, sep=' ').reshape(len(states),len(ids) or 1)
    assert all(np.all((row >= 0) & (row <= len(t))) for (t, _), row in zip(states,values))
    return values if ids else values[:, 0]


def make_states(seed, count, long=False):
    """No command identity affects the fixtures."""
    rng = random.Random(seed)
    words = 'blue x9 Red record field_2 X a bb 15 44 end start zero run dot'.split()
    def word():
        if rng.random() < .20:
            return rng.choice(['(a b)', '[x]', '{one}', '(x (p q))', '"hi there"'])
        return rng.choice(words)
    states = []
    texts = set()
    while len(states) < count:
        lines = []
        for _ in range(rng.randint(5, 9) if long else rng.randint(1, 4)):
            parts = [word() for _ in range(rng.randint(1, 5))]
            sep = rng.choice([' ', ' ', ' ', '  ', '\t', '-', ' / ', ', '])
            line = rng.choice(['', ' ', '   ', '\t', '']) + sep.join(parts)
            line += rng.choice(['', '', '.', '!', '  ', '.  Next?'])
            lines.append(line)
            if rng.random() < .25:
                lines.append('')
        text = '\n'.join(lines)
        if text in texts or not ((90 <= len(text) <= 200) if long else (5 <= len(text) <= 80)):
            continue
        states.append((text, rng.randrange(len(text) + 1)))
        texts.add(text)
    return states


def fixtures():
    sets = [make_states(k, n, long) for k,n,long in
            ((274031,1024,False),(274049,32,False),(274061,48,False),(274073,32,True))]
    all_text = [t for items in sets for t,_ in items]
    assert len(set(all_text)) == len(all_text)
    return sets
