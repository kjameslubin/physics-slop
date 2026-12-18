"""Follow-up. Infer the entire program from one shell trajectory."""
from collections import Counter
import random
from statistics import median
from control import METHODS, rank
from trials import (SEEDS, Observer, libraries, ordered, learn_policy, timer, collect,
                    replay, write, model_digest, tutorial, path_training, teacher)

def fit(g, lessons, order):
    # A multi-character, single-component operand other than '..' cannot trigger
    # a special action in this grammar. Use these rows to reject candidates early.
    probes = [(g.locate(s.here)+(c,), t.ok) for s, c, t in lessons
              if c and len(c) > 1 and '/' not in c and c != '..']
    observer = Observer(g)
    attempts = 0
    for index, guard in enumerate(order, 1):
        if any(observer.test(guard, node) != ok for node, ok in probes):
            continue
        attempts += 1
        try:
            policy, _ = learn_policy(g, guard, lessons)
        except ValueError:
            continue
        return guard, policy, index, attempts, len(probes)
    raise ValueError("No consistent program")

def main():
    with tutorial() as (root, g):
        cmds = path_training()
        observed = teacher(root, g, cmds)
        lessons = list(zip([g.start]+[r.state for r in observed[:-1]], cmds, observed, strict=True))
    lib = libraries(g)
    methods = ['scratch','parts','ls',*METHODS]
    logs = []
    for seed in range(SEEDS):
        arms = methods.copy()
        random.Random(200+seed).shuffle(arms)
        for arm in arms:
            start = timer()
            order = (rank if arm in METHODS else ordered)(arm, lib, seed)
            guard, policy, candidates, attempts, num = fit(g, lessons, order)
            elapsed = timer()-start
            logs.append(dict(arm=arm, seed=seed, guard=guard, policy=policy,
                             candidates=candidates, policy_fits=attempts, ms=elapsed))
    # Freeze decisions before collecting test outcomes.
    record = dict(sha256=model_digest(), trajectory=len(cmds), direct_moves=num, logs=logs)
    write('joint-programs.json', record)
    boards = collect()
    cache = {}
    for row in logs:
        key = row['guard'], tuple(sorted(row['policy'].items()))
        if key not in cache:
            hits = Counter()
            for board in boards:
                hits.update(replay(board, row['guard'], row['policy'])[0])
            cache[key] = hits
        row['hits'] = cache[key]
    summary = {}
    for arm in methods:
        rows = [r for r in logs if r['arm'] == arm]
        stats = {k:median(r[k] for r in rows) for k in ('candidates','policy_fits','ms')}
        stats['mean_hits'] = {k:sum(r['hits'][k] for r in rows)/len(rows) for k in rows[0]['hits']}
        stats['guards'] = [dict(guard=g, count=n) for g,n in Counter(r['guard'] for r in rows).items()]
        print(arm,stats)
        summary[arm] = stats
    write('joint-scores.json', dict(trajectory=len(cmds), direct_moves=num, summary=summary))

if __name__ == '__main__':
    main()
