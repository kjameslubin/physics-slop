"""Exploratory, after viewing test results. No new questions or weights."""
from results import *

def reuse(a,mode):
    # Use only the seventh answer, six-example fits, and recorded search output.
    # Charge for the entire committee even for a fixed query. Charge for rechecking
    # the answer even if the selector has already computed its predictions.
    r=take(a,mode)
    case=decode(r['query'])
    steps=a['six']['raw_steps']+a['edits']['primitive_steps']
    if mode in a['selectors']:steps+=a['selectors'][mode]['primitive_steps']
    for j,path in enumerate(a['paths']):
        steps+=len(path)
        if predict(case,path)==r['answer'].encode():
            return dict(index=j,program=path,steps=steps)
    return dict(index=None,program=r['program'],steps=steps+r['raw_steps'])

def main():
    amendment()
    items=list(chain.from_iterable(read(f'draw-{s}.json') for s in SEEDS))
    variants={}
    for lib in vocabularies():
        variants[lib]={}
        for mode in MODES[1:]:
            outcomes=[reuse(t['arms'][lib],mode) for t in items]
            variants[lib][mode]=outcomes
    # Check all decisions against the same saved test suite only after selection.
    for i,row in enumerate(items):
        seed,j=map(int,row['tid'].split('.'))
        t=task(seed,j)
        for lib,arms in variants.items():
            for mode,rows in arms.items():
                item=rows[i];p=item.pop('program');original=take(row['arms'][lib],mode)
                if p:
                    assert engine.run(t.demos,p)==t.goals
                    assert predict(decode(original['query']),p)==original['answer'].encode()
                ok=bool(p and engine.run(t.guards,p)==t.truth)
                item.update(tid=t.tid,verified=ok,passes=ok and item['steps']<=CAP,prior=passes(original))
    summary={}
    for lib,arms in variants.items():
        summary[lib]={}
        for mode,rows in arms.items():
            orig=sum(r['prior'] for r in rows)
            summary[lib][mode]=dict(previous=orig,solved=sum(r['passes'] for r in rows),
                work=sum(r['steps'] for r in rows),over_cap=sum(r['steps']>CAP for r in rows),
                kept=sum(r['index']==0 for r in rows),other=sum(bool(r['index']) for r in rows),
                restart=sum(r['index'] is None for r in rows),
                wins=[r['tid'] for r in rows if r['passes'] and not r['prior']],
                losses=[r['tid'] for r in rows if not r['passes'] and r['prior']],
                draws=[sum(r['passes'] for r in rows if r['tid'].startswith(str(seed))) for seed in SEEDS])
        print(lib,[(m,s['previous'],s['solved'],s['work']) for m,s in summary[lib].items()])
    write('reuse.json',dict(exploratory=True,summary=summary,details=variants))

if __name__=='__main__':main()
