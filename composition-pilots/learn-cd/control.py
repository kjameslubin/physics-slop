"""Post-hoc comparison with a general preference for simple positive equalities."""
from trials import ordered, train, collect, audit

METHODS = ('simple', 'simple_parts', 'simple_ls')
PREFIX = 'control-'

def rank(arm, lib, seed):
    order = ordered('scratch', lib, seed)
    _, sizes, inherited = lib
    # Prefer fields with few distinct values, then positive tests, then equality.
    # Never inspect a field name, its values or labels to rank the fields.
    def priority(p):
        return (sizes[p[3]], p[2], p[4] != 'eq')
    base = sorted(order[2:], key=priority)
    if arm == 'simple_parts':
        old = set(inherited['parts'])
        base.sort(key=lambda p: p not in old)
    if arm == 'simple_ls':
        calls = ordered('ls', lib, seed)
        base = [p for p in calls if p[0] == 'call'] + base
    return order[:2] + base

if __name__ == '__main__':
    for extra in (False, True):
        train(extra, METHODS, rank, PREFIX)
    audit(collect(), METHODS, PREFIX)
