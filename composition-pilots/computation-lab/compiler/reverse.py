"""A second task. Acquire an independent six-token program and try the saved rule."""
from benchmark import *
from search import learn
from basis import CURSOR

REVERSE="""SELECT b.rev FROM events AS a JOIN events AS b ON b.file=a.file
           WHERE a.rev=? AND b.rev <> a.rev
           GROUP BY b.rev ORDER BY count(*) DESC, b.rev ASC LIMIT 3"""

class Reverse(Teacher):
    def run(self,q):return tuple(v for v, in self.db.execute(REVERSE,(q,)))

def rev_batch(name,seed):
    t,_=batch(name,seed)
    qs=sorted({r[1] for r in t});random.Random(seed).shuffle(qs)
    return t,qs

def acquire():
    table,qs=rev_batch('fit',921)
    result=learn(table,qs,Reverse(table),False,CURSOR,20)
    dump('second-program.json',result)
    if result['program']:print('new shape',lower(result['program'],4).signature())

def evaluate():
    record=read(ROOT/'second-program.json')
    code=record['program']
    log=read(ROOT/'frozen.json')
    train=[rev_batch('fit',921),rev_batch('tune',922)]
    compiled={m:compile_fixed(code,train,m,log['rule']) for m in ('direct','static','reuse')}
    (ROOT/'transferred.c').write_text('#include "walk.h"\n\n'+compiled['reuse'][0].src)
    test,qs=rev_batch('test',923)
    result=run_bench(code,compiled,test,qs,Reverse)
    result.update(discovery_ms=record['fit_ms'],rule=log['rule'])
    dump('transfer.json',result)
    print(result['scores'],result['medians'],result['crossover'],result['cold'])

if __name__=='__main__':
    if sys.argv[1:] == ['--acquire']:acquire()
    elif sys.argv[1:] == ['--evaluate']:evaluate()
    else:raise SystemExit('Use --acquire or --evaluate')
