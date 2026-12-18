"""Read-only review. Run with python3 -B check.py. Use the sibling experiments."""
import csv
import json
import random
import sys
from itertools import combinations
from pathlib import Path
from statistics import mean

sys.dont_write_bytecode = True
root = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(root / 'argv-lab'), str(root / 'future-search')]
from learner import Request, Space
from final import test_tasks
from screen import policy
from solve import fit_task, pack, run
from suites import oracle, unix
from world import apply


def data(name):
    return json.loads((root / name).read_text())


def records(name):
    with (root / name).open(newline='') as f:
        return list(csv.DictReader(f))


def costs():
    rows = records('toy-model-compression-4bit/results/replication.csv')
    print('Character prediction, paired seeds', len(rows),
          {k: mean(float(r[k]) for r in rows) for k in ('early_pct', 'late_pct', 'changed_pct')})
    updates = data('fork-pilot/confirmation.json')
    for method in ('append', 'replay'):
        group = updates[method]
        print(method, len(group), 'seeds', {k: mean(r[k] for r in group)
              for k in ('mixed', 'old', 'changed', 'update_macs', 'total_macs')})
    rows = records('composition-review/replication-scores.csv')
    passed = []
    for method in ('plain', 'mined'):
        rs = [r for r in rows if r['limit'] == '1024' and r['mode'] == method]
        passed.append({(r['model'], r['seed'], r['task']) for r in rs if r['passed'] == '1'})
        print(method, len(passed[-1]), '/', len(rs), 'transitions', sum(int(r['steps']) for r in rs),
              'recorded seconds', sum(float(r['seconds']) for r in rs))
    assert passed[0] == passed[1]


def options():
    space = Space('civ')
    files = {'basket.txt': (root / 'argv-lab/files/basket.txt').read_text()}
    requests = {f: Request.bind(f, ('apple', 'basket.txt'), files) for f in ('', 'c', 'cv')}
    answers = {'': 'apple\n', 'c': '1\n', 'cv': 'pear\nbanana\n'}
    for size in (2, 3):
        for pair in combinations(requests, size):
            state = space.initial
            for flag in pair:
                state = space.fit(state, requests[flag], answers[flag])
            print('Examples', pair, 'survivors', state.count if state else 0)
            if pair == ('', 'c'):
                print('Predictions for -cv', dict(space.votes(state, requests['cv'])))


def questions():
    blocks = [b for group in ('lists', 'counts', 'scalar')
              for b in data(f'experimental-design/fresh-{group}.json')['rows']]
    for method in ('fixed', 'typed'):
        matches = []
        for b in blocks:
            arm = b['arms'][method]
            for name, answer in arm['answers'].items():
                ids = [i for i, prediction in enumerate(arm['pred']) if prediction == answer]
                assert ids[0] == arm['choices'][name]
                matches.append([i in b['valid'][name] for i in ids])
        print(method, len(blocks), 'blocks', len(matches), 'interpretations',
              'first', sum(m[0] for m in matches), 'last', sum(m[-1] for m in matches),
              'all matching candidates pass', sum(map(all, matches)),
              'expected under uniform selection', sum(map(mean, matches)))


def additional_inputs():
    # New inputs for known definitions. Each task gets the same cases.
    rng = random.Random(1720617)
    words = (b'ax', b'by', b'cz', b'AX', b'By', b'CZ', b'tax', b'byway', b'other')
    for n in range(64):
        rows = []
        for _ in range(n % 16):
            line = rng.choice((b' ', b'  ', b'\t')).join(rng.choices(words, k=rng.randint(1, 4)))
            rows.append(line + b'\n')
            if rng.randrange(4) == 0:
                rows.append(rows[-1])
        yield tuple(rows), tuple(rng.sample(words[:6], 3))


def test_sort_key(case, program):
    # Diagnostic only. Keep the stored program and change only the key for sort.
    value, args = case
    for op in program:
        if op == 'sort':
            value = tuple(sorted(value, key=lambda line: line.removesuffix(b'\n')))
        else:
            value = apply(op, value, args, None)
    return b''.join(value)


def replay():
    tasks = test_tasks()  # Verifies the original experiment's input hashes.
    calls = data('future-search/selection.json')['experimental']
    weights = policy()
    extra = tuple(additional_inputs())
    # Post hoc control for the difference between sorting records with and without LF.
    spaces = tuple((tuple(x.replace(b'\t', b' ') for x in rows), args) for rows, args in extra)
    batches = (extra, spaces)
    targets = [[tuple(oracle(rows, args, t.code) for rows, args in cases) for t in tasks]
               for cases in batches]
    checked = set()
    for seed in (1009, 2017):
        old = data(f'future-search/test-{seed}.json')
        passed = {}
        for kind in ('review', 'future', 'blend'):
            ok = set()
            lost = [set(), set()]
            for i, (t, r) in enumerate(zip(tasks, old[kind + '_mined'], strict=True)):
                lib = pack(calls, seed + 997 * i)
                current = fit_task(t, lib, kind, weights)
                if current['program'] is not None:
                    current['program'] = list(current['program'])
                assert r['tid'] == t.tid
                for key in ('program', 'proposals', 'raw_steps', 'valid'):
                    assert current[key] == r[key], (seed, kind, i, key)
                if r['valid']:
                    ok.add(i)
                    for batch, cases in enumerate(batches):
                        for j, actual in enumerate(run(cases, r['program'])):
                            expected = targets[batch][i][j]
                            if actual != expected:
                                lost[batch].add(i)
                                if i != 22:
                                    assert 'sort' in r['program']
                                    assert test_sort_key(cases[j], r['program']) == expected
                                case = (batch, i, j)
                                if case not in checked:
                                    assert unix(cases[j], t.code) == expected, case
                                    checked.add(case)
            print(seed, kind, 'original', len(ok), 'lost with tabs', sorted(lost[0]),
                  'lost with spaces', sorted(lost[1]))
            passed[kind] = ok - lost[0] - lost[1]
        neural = passed['future']
        print('Neural solves missed by hand rule', sorted(neural - passed['review']))
        both = neural - passed['review'] - passed['blend']
        print('Neural solves missed by both other methods', [(i, tasks[i].shape) for i in sorted(both)])
    print('Distinct failed cases checked against local Unix tools', len(checked))
    print('Cases reconciled by excluding LF from the sort key',
          sum(i != 22 for _, i, _ in checked))


if __name__ == '__main__':
    costs()
    options()
    questions()
    replay()
