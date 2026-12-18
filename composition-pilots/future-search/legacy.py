"""Separate timing ablation on the old grep action table, which was not promoted."""
import io
import screen
from final import test_tasks,SEEDS,same
from screen import *
from lock import check

def original_call(idx,loops,counts):
    policy=world.tables['grep']
    tok=world.loops['grep']
    def run(xs,args):
        # Only canonical LF records can cross the old byte serialization boundary.
        if not all(x.endswith(b'\n') and x.count(b'\n')==1 for x in xs):
            counts['noncanonical']+=1
            return tuple(x for x in xs if args[idx] in x)
        m=world.VM(world.Shell(None,None,None),world.Query('grep','',args[idx].decode()))
        m.stack.append((io.BytesIO(b''.join(xs)),None))
        m.event='ready'
        counts['calls']+=1
        while m.code is None:
            if loops and m.event==tok['trigger']:
                counts['loops']+=1
                world.invoke(m,tok,False)
            else:m.step(policy[m.event])
        counts['steps']+=m.ticks
        return tuple(m.output)
    return run

def main():
    check()
    tasks=test_tasks()
    counts={'old_loop':Counter(),'old_table':Counter()}
    def build(calls,seed,backend):
        choices=pack([],seed)
        original=[(b,original_call(i,backend=='old_loop',counts[backend]),True) for i,b in enumerate(calls)]
        choices[False]=original+choices[False]
        return choices
    screen.pack=build
    arms={name:(load('selection.json')['rule'],HAND[:3],name) for name in counts}
    seed=SEEDS[0]
    data,duration=timed(tasks,arms,policy(),seed)
    same(data['old_loop'],data['old_table'])
    same(data['old_loop'],load(f'test-{seed}.json')[load('selection.json')['rule']+'_hand'])
    assert counts['old_table']['loops']==0 and counts['old_loop']['loops']>0
    for k in ('calls','steps','noncanonical'):assert counts['old_table'][k]==counts['old_loop'][k]
    save('legacy.json',dict(runs=data,counts=counts,elapsed_ms=duration,
                            metrics={a:metrics(rows) for a,rows in data.items()}))
    print(counts,flush=True)
if __name__=='__main__':main()
