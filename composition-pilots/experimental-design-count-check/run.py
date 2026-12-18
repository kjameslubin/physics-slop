"""Check one saved example. Both display modes verify both cases."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
SRC = HERE.parent / 'experimental-design'
EXPECTED = HERE / 'expected.json'
KINDS = ('entries', 'direct', 'total', 'hits')
LABELS = ('immediate entries', 'immediate files', 'recursive files', 'matching recursive files')
HASHES = {
    'lock.json': '4efccdc8ea112d985727431dcfb325d0f32fdc0615956bda996b6b4b03f2d3db',
    'final-lock.json': 'eca6740e918bd46c098e15c6066a7950aa8c31c5333147a7039af7d6ca61e349',
    'fresh-counts.json': '5a092c01374f21c40efea847353a8e40358382b93d4b4941823fa0e5a2425d43',
}


def read(p):
    return json.loads(p.read_text())


def require(condition, message):
    if not condition:
        raise ValueError(message)


def check_source():
    for name, digest in HASHES.items():
        require(hashlib.sha256((SRC / name).read_bytes()).hexdigest() == digest, name + ' changed')
    for manifest in ('lock.json', 'final-lock.json'):
        for name, digest in read(SRC / manifest).items():
            require(hashlib.sha256((SRC / name).read_bytes()).hexdigest() == digest, name + ' changed')


def independent(home, suffix):
    # No use of the VM, labels, saved predictions or target() for these counts.
    with os.scandir(home) as entries:
        items = list(entries)
    files = [name for _, _, names in os.walk(home) for name in names]
    return [len(items), sum(x.is_file() for x in items), len(files),
            sum(x.endswith(suffix) for x in files)]


def snapshot(home):
    return sorted(str(p.relative_to(home)) + ('/' if p.is_dir() else '') for p in home.rglob('*'))


def replay(expected):
    check_source()
    sys.path.insert(0, str(SRC))
    import confirm_edits as frozen
    row = read(SRC / 'fresh-counts.json')['rows'][0]
    require((row['seed'], row['scope'], row['flip']) == (9532742, 'current', False), 'wrong block')
    arm = row['arms']['typed']
    actions = read(SRC / 'typed.json')['I']['actions']
    require(len(actions) == 8 and actions == arm['info']['actions'], 'wrong edit script')
    codes = row['search']['programs']
    programs = [frozen.vm.compile_words(frozen.PAIR, code) for code in codes]
    report = dict(seed=row['seed'], scope=row['scope'], flip=row['flip'], demo=0,
                  order=LABELS, script=actions, candidates=len(codes), source=HASHES, cases={})
    with TemporaryDirectory() as folder:
        root = Path(folder)
        source, dirs, suffix = frozen.fixture(root / 'base', row['seed'], 0, row['flip'], 'counts')
        start = dirs['current']
        before = snapshot(start)
        where = frozen.focus(source, programs)
        require(source.root.joinpath(*where) == start and suffix == '.txt', 'wrong location or suffix')
        report['suffix'] = suffix
        for case, script in [('edited', actions), ('original', [])]:
            disk = frozen.mutate(root / case, source, where, script)
            home = disk.root.joinpath(*where)
            observed = independent(home, suffix)
            guesses = [frozen.predict(disk, p) for p in programs]
            if case == 'edited':
                require([list(x) if x is not None else None for x in guesses] == arm['pred'],
                        'replay disagrees with saved predictions')
                require([arm['answers'][k] for k in KINDS] == [['I', n] for n in observed],
                        'independent counts disagree with recorded reference answers')
            else:
                require(snapshot(home) == before, 'unedited copy differs from start')
            answer = observed[2]  # Same intended meaning in both cases.
            meanings = [label for n, label in zip(observed, LABELS) if n == answer]
            matches = [i for i, y in enumerate(guesses) if y == ('I', answer)]
            require(matches and frozen.select(guesses, ('I', answer)) == matches[0], 'wrong tie-break')
            if case == 'edited':
                require(matches[0] == arm['choices']['total'], 'saved choice differs')
            report['cases'][case] = dict(observed=observed, names=snapshot(home), answer=answer,
                 meanings=meanings, matches=len(matches), first_index=matches[0], first=codes[matches[0]],
                 last_index=matches[-1], last=codes[matches[-1]])
        require(snapshot(start) == before, 'source fixture changed')
    report['mismatches'] = []
    for case, data in report['cases'].items():
        require(len(expected[case]) == 4, 'four expectations required')
        for label, want, got in zip(LABELS, expected[case], data['observed']):
            if want != got:
                report['mismatches'].append([case, label, want, got])
    return report


def run_child(path):
    p = subprocess.run([sys.executable, '-B', str(HERE / 'run.py'), '--check', str(path)],
                       capture_output=True, text=True, timeout=40)
    if p.returncode not in (0, 3):
        raise RuntimeError((p.stderr or 'unexpected child failure').strip().splitlines()[-1])
    data = json.loads(p.stdout)
    require(bool(data['mismatches']) == (p.returncode == 3), 'wrong exit status')
    return data


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('--case', choices=['both', 'original', 'edited'], default='both',
                     help='choose display, both cases remain mandatory')
    cli.add_argument('--json', action='store_true')
    cli.add_argument('--check', type=Path, help=argparse.SUPPRESS)
    args = cli.parse_args()
    if args.check:
        result = replay(read(args.check))
        print(json.dumps(result))
        return 3 if result['mismatches'] else 0
    expected = read(EXPECTED)
    if not args.json:
        print('Order:', ', '.join(LABELS))
        print('Expected GOOD (edited)', expected['edited'], 'and BAD (original)', expected['original'], flush=True)
    result = run_child(EXPECTED)
    if result['mismatches']:
        print('FAIL', result['mismatches'])
        return 1
    with TemporaryDirectory() as tmp:
        changed = read(EXPECTED)
        changed['edited'][2] += 1
        copy = Path(tmp) / 'expected.json'
        copy.write_text(json.dumps(changed))
        control = run_child(copy)
    only_error = [['edited', 'recursive files', 11, 10]]
    if control != dict(result, mismatches=only_error):
        print('FAIL: changed expectation did not produce exactly the required error')
        return 1
    result.update(expected=expected, negative_control=dict(exit_code=3, mismatch=only_error), status='PASS')
    if args.json:
        print(json.dumps(result, indent=2))
        return 0
    for case, data in result['cases'].items():
        if args.case not in ('both', case):
            continue
        print('GOOD' if case == 'edited' else 'BAD', case, 'expected', expected[case],
              'observed', data['observed'])
        if case == 'edited':
            print('Eight edits give 8 files and 3 folders at the top, 2 files below and 5 .txt files in total.')
            print('Of the four meanings, only recursive files gives 10.')
        else:
            print('All 7 files are top-level .txt files. All four meanings give 7.')
        print(f"  {data['matches']}/{result['candidates']} programs predict {data['answer']}."
              f" First match by search order: {' '.join(data['first'])}.")
    print('Switch between --case original and --case edited to see the effect of applying the eight edits.')
    print('PASS. Both cases matched. Changing only the expected recursive count to 11 failed as required (observed 10).')
    return 0


if __name__ == '__main__':
    try:
        sys.exit(main())
    except Exception as exc:
        print('NOT RUN:', type(exc).__name__, str(exc), file=sys.stderr)
        sys.exit(2)
