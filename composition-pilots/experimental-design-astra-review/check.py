"""Recount the saved experiment and replay small examples with temporary fixtures."""
import csv
import hashlib
import importlib.util
import json
import sys
import tempfile
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
SRC = HERE.parent / 'experimental-design'
sys.path.insert(0, str(SRC))
import confirm_edits as ex
spec = importlib.util.spec_from_file_location('stress_fixture', SRC / 'verify.py')
stress = importlib.util.module_from_spec(spec)
spec.loader.exec_module(stress)  # import the fixture without running the CSV writer


def load(name):
    return json.loads((SRC / (name + '.json')).read_text())


def matching(arm, task):
    return [i for i, value in enumerate(arm['pred']) if value == arm['answers'][task]]


def recount(rows):
    methods = {}
    for name in rows[0]['arms']:
        totals = Counter()
        for row in rows:
            a = row['arms'][name]
            ix = {k: 0 if name == 'initial' else next(iter(matching(a, k)), None)
                  for k in row['valid']}
            ok = [k for k, j in ix.items() if j in row['valid'][k]]
            assert ix == a['choices'] and ok == a['passed']
            distinct = len({json.dumps(v) for v in a.get('answers', {}).values()})
            assert distinct == a.get('separates', 0)
            totals.update(passed=len(ok), n=len(ix), full=int(len(ok) == len(ix)),
                          separable=distinct, inner=a.get('info', {}).get('cost', {}).get('inner', 0))
        methods[name] = dict(totals)
    return dict(coverage=sum(bool(ids) for r in rows for ids in r['valid'].values()), methods=methods)


def order_test(rows):
    counts = Counter()
    for r in rows:
        a, codes = r['arms']['typed'], r['search']['programs']
        for task, valid in r['valid'].items():
            ids = matching(a, task)
            shortest = min(len(codes[i]) for i in ids)
            short = [i for i in ids if len(codes[i]) == shortest]
            counts.update(first=int(ids[0] in valid), last=int(ids[-1] in valid),
                          mixed=int(any(i not in valid for i in ids)),
                          mixed_shortest=int(any(i not in valid for i in short)),
                          expected_uniform=len(set(valid).intersection(ids)) / len(ids),
                          expected_shortest_uniform=len(set(valid).intersection(short)) / len(short))
    return dict(counts)


def saved():
    out = {}
    for name in ('lock', 'final-lock'):
        lock = load(name)
        assert all(hashlib.sha256((SRC / f).read_bytes()).hexdigest() == h for f, h in lock.items())
        out[name + '_hashes_checked'] = len(lock)
    old, new = load('before-type-fix'), load('final-lock')
    out['changed_lock_entries'] = [k for k in old.keys() | new.keys() if old.get(k) != new.get(k)]
    two = load('two-edit')
    j = two['choices']['active']['index']
    out['two_edit'] = dict(first=two['hits'][0], best_rival=max(two['one_edit']['hits']),
                           proposal=two['beam']['at'][j], selected=two['hits'][j],
                           same_random_edit=two['choices']['active']['stats']['actions'] ==
                           two['choices']['random']['stats']['actions'])
    results, data = {}, {}
    for name in ('discovery', 'deep', 'lists', 'counts', 'scalar', 'scalar-follow',
                 'fresh-lists', 'fresh-counts', 'fresh-scalar'):
        obj = load(name)
        data[name] = rows = obj['rows']
        results[name] = recount(rows)
        for arm, vals in results[name]['methods'].items():
            assert all(obj['totals'][arm][k] == v for k, v in vals.items())
    out['saved'] = results
    costs, selected, orders = Counter(), {}, {}
    expected = {}
    fresh = []
    for fam, tag in [('lists', 'SS'), ('counts', 'I'), ('scalar', 'S')]:
        train = data['scalar-follow' if tag == 'S' else fam]
        rows = data['fresh-' + fam]
        assert {r['seed'] for r in train}.isdisjoint(r['seed'] for r in rows)
        assert len({(r['seed'], r['flip'], r['scope']) for r in rows}) == len(rows) == 16
        fresh += rows
        orders[fam] = order_test(rows)
        model = load('typed')[tag]
        info = [r['arms']['active']['info'] for r in train]
        points = [sum(v) for v in zip(*(row['points'] for row in model['details']))]
        best = max(range(len(info)), key=lambda i: (points[i], -len(info[i]['actions'])))
        assert model['credit'] == points and best == model['index']
        assert model['actions'] == info[best]['actions']
        selected[fam] = dict(index=best, points=points[best], length=len(model['actions']))
        costs.update(train_trees=sum(v['choices'] for v in info), train_edits=sum(v['edits'] for v in info),
                     cross_replays=sum(len(v['points']) for v in model['details']),
                     train_edit_inner=sum(v['cost']['inner'] for v in info),
                     cross_case_inner=sum(v['cost']['inner'] for v in model['details']))
        for r in rows:
            s = r['search']
            assert r['arms']['typed']['info']['actions'] == model['actions']
            costs.update(beam=s['steps'], first_fit=s['at'][0], extra_trials=s.get('follow', 0),
                         typed_inner=r['arms']['typed']['info']['cost']['inner'])
            for m, a in r['arms'].items():
                for k, j in a['choices'].items():
                    key = (fam, str(r['seed']), str(int(r['flip'])), r['scope'], m, k)
                    expected[key] = (' '.join(s['programs'][j]) if j is not None else '',
                                     str(j in r['valid'][k]))
    costs['prior_extra_trials'] = sum(v['trials'] for v in data['scalar-follow'])
    assert all(r['search']['steps'] - r['search']['at'][0] == 8192 for r in fresh)
    out['fresh_pre_expansion_coverage'] = sum(any(i < len(r['search']['at']) for i in v)
                                               for r in fresh for v in r['valid'].values())
    out['fresh_totals'] = recount(fresh)
    out.update(costs=dict(costs), chosen=selected, order_test=orders,
               seeds=len({r['seed'] for r in fresh}), blocks=len(fresh),
               blind={f: dict(mean=sum(v)/len(v), maximum=max(v)) for f, v in load('blind').items()})
    csv_stats = Counter()
    with (SRC / 'answers.csv').open(newline='') as fp:
        for row in list(csv.reader(fp))[1:]:
            assert expected.pop(tuple(row[:6])) == tuple(row[6:8])
            passed = row[7] == 'True'
            csv_stats.update(rows=1, passed=int(passed), lost=int(passed and int(row[8]) != 24))
    assert not expected
    assert csv_stats['rows'] == 1040
    out['csv'] = dict(csv_stats)
    return out


def replay(root, family):
    r = load('fresh-' + family)['rows'][0]
    seed, flip, scope = r['seed'], r['flip'], r['scope']
    demos = [ex.fixture(root / str(i), seed, i, flip, family) for i in range(6)]
    codes = r['search']['programs']
    ps = [ex.vm.compile_words(ex.PAIR, code) for code in codes]
    a = r['arms']['typed']
    nd, pred, info = ex.plan(root / 'query', demos[0][0], ps, seed, 'memory', a['info']['actions'])
    assert json.loads(json.dumps(pred)) == a['pred'] and info['cost']['inner'] == a['info']['cost']['inner']
    tests = [ex.protocol.test(root / ('t' + str(i)), seed + 54000, i, flip) for i in range(24)]
    extra = [stress.varied(root / ('x' + str(i)), i, flip) for i in range(24)]
    results = {}
    for k, j in a['choices'].items():
        answer = ex.target(ex.project_row(nd), scope, k)
        assert list(answer) == a['answers'][k] and pred.index(answer) == j
        candidates = matching(a, k)
        def hits(i, fixtures):
            return sum(ex.predict(v[0], ps[i]) == ex.target(v, scope, k) for v in fixtures)
        valid = [i for i in candidates if hits(i, tests) == 24]
        assert valid == [i for i in candidates if i in r['valid'][k]] and hits(j, extra) == 24
        results[k] = dict(answer=answer[1], program=codes[j], matching=len(candidates),
                          matching_pass24=len(valid), chosen_extra_hits=24)
    return dict(demos=[ex.target(v, scope, next(iter(results)))[1] for v in demos], checks=results)


def first_names(v, scope):
    files = sorted(p for p in v[1][scope].rglob('*') if p.is_file())
    hit = next((p.name for p in files if p.name.endswith(v[2])), None)
    name = files[0].name
    return [('S', x) if x is not None else None for x in (name, hit, name.lower(), name.strip())]


def pilot(root):
    seed, scope = ex.SEEDS[0], 'current'
    ds = [ex.fixture(root / str(i), seed, i, False, 'scalar') for i in range(6)]
    wit = [ex.f.paired.make_case(root / ('w'+str(i)), seed+7100+i, False, False) for i in range(2)]
    assert all(len(set(first_names(v, scope))) == 1 for v in ds)
    y = [first_names(v, scope)[0] for v in ds]
    ps, log = ex.beam([v[0] for v in ds + wit], y)
    ps, trials = ex.expand([list(p) for p in ps], [v[0] for v in ds], y)
    bank = [r['arms']['active']['info']['actions'] for r in load('scalar-follow')['rows']]
    saved_id = load('typed')['S']['index']
    plans = {}
    for j, script in enumerate(bank):
        q, pred, info = ex.plan(root / ('p'+str(j)), ds[0][0], ps, seed, 'memory', script)
        plans[j] = ex.project_row(q), pred, info
    scores, groups = ex.score([v[1] for v in plans.values()], True)
    chosen = max(range(len(scores)), key=lambda i: (scores[i], -len(bank[i])))
    tests = [ex.protocol.test(root / ('t'+str(i)), seed+54000, i, False) for i in range(24)]
    before = len(set(zip(*(first_names(v, scope) for v in tests))))
    for i in range(1, 24, 2):
        for home in tests[i][1].values():
            ex.vm.emit(home / '  !start' / (' MiX'+str(i)+(tests[i][2] if i%3 else '.other ')))
    valid, arms = ex.evaluation(plans, ps, tests, scope, lambda v,s,k: first_names(v,s)[k], range(4))
    top_choices = arms[chosen]['choices']
    winners = [[op[2] for op in ps[top_choices[k]]] for k in range(4)]
    correct = [[op[2] for op in ps[valid[k][0]]] for k in range(4)]
    return dict(top_codes=winners, first_valid_codes=correct, proposals=log['steps'], extra_trials=trials, fits=len(ps), signatures=groups,
                original_unique_targets=before, modified_unique_targets=4, valid_counts=list(map(len,valid.values())),
                stored_index=saved_id, top_split_index=chosen, split=scores,
                separated=[arms[i]['separates'] for i in plans], passed=[arms[i]['passed'] for i in plans])


if __name__ == '__main__':
    assert __debug__
    report = saved()
    with tempfile.TemporaryDirectory() as folder:
        base = Path(folder)
        report['live'] = {f: replay(base / f, f) for f in ('counts', 'scalar')}
        report['first_name_pilot'] = pilot(base / 'first')
    (HERE / 'evidence.json').write_text(json.dumps(report, indent=2) + '\n')
    print('Checked saved results, two original blocks and one first-name pilot.')
