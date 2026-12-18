"""Replay changing tables using preselected methods. Keep all scores, including early losses."""
from benchmark import *
from reverse import rev_batch

def crossover(history):
    return dict(first=next((i+1 for i,t in enumerate(history) if t>0),None),
                sustained=next((i+1 for i in range(len(history)) if min(history[i:])>0),None),
                final_margin_ms=history[-1])

def main():
    log=read(ROOT/'frozen.json');code=cursor()
    bench=read(ROOT/'benchmark.json')
    assert bench['frozen_sha256']==hashlib.sha256((ROOT/'frozen.json').read_bytes()).hexdigest()
    w=lower(code,4)
    train=[batch('fit',721),batch('tune',722)]
    m=compile_fixed(code,train,'static')
    trial,lib,p,_=optimize(code,*train)
    # Apply the previously selected rule, even if the repeated profile disagrees.
    t=transfer(w,log['rule'])
    assert t in lib.fns
    systems={'static':m[:2],'tuned':(lib,t)}
    cold={n:bench['cold'][n]['cost_ms'] for n in systems}
    repeated={'static':m[2]['cost_ms'],'tuned':trial['cost_ms']}
    table,_=batch('test',723)
    cuts=[i for i in range(1,len(table)) if table[i][1]!=table[i-1][1]]+[len(table)]
    assert len(cuts)==len({r[1] for r in table})
    records=[];totals={m:0. for m in systems}
    for step in range(64):
        n=len(cuts)-32*(63-step)
        table_i=table[:cuts[n-1]]
        qs=sorted(set(r[2] for r in table_i));random.Random(321+step).shuffle(qs)
        names=list(systems)
        if step%2:names.reverse()
        outputs={};elapsed={}
        for name in names:
            native,plan=systems[name]
            gc.collect()
            start=clock()
            handle=Handle(native,plan,table_i)
            mid=clock()
            outputs[name]=[handle.run(q) for q in qs]
            end=clock()
            handle.close()
            elapsed[name]=dict(setup_ms=mid-start,query_ms=end-mid,batch_ms=end-start)
            totals[name]+=end-start
        assert outputs['static']==outputs['tuned']
        oracle=Teacher(table_i)
        assert [oracle.run(q) for q in qs[:32]]==outputs['tuned'][:32]
        oracle.db.close()
        cumulative={name:cold[name]+totals[name] for name in systems}
        second={name:repeated[name]+totals[name] for name in systems}
        records.append(dict(pass_id=step+1,commits=n,files=len(qs),rows=len(table_i),
                            timing=elapsed,cumulative_ms=cumulative,repeat_ms=second))
    data=dict(queries=sum(r['files'] for r in records),independent_sqlite_checks=64*32,
              batches=records,prior_cold_ms=cold,repeated_cold_ms=repeated,repeat_winner=trial['winner'])
    for key in ('cumulative_ms','repeat_ms'):
        data[key]=crossover([r[key]['static']-r[key]['tuned'] for r in records])
        print(key,data[key],records[-1][key],flush=True)
    dump('refresh.json',data)
    # This comparison runs only after the transfer plan and timings are saved.
    assert (ROOT/'transfer.json').exists()
    reverse=read(ROOT/'second-program.json')['program']
    fresh,lib,plan,_=optimize(reverse,rev_batch('fit',921),rev_batch('tune',922))
    print('fresh reverse tuning',fresh['cost_ms'],fresh['winner'],'vs',read(ROOT/'transfer.json')['cold']['reuse'])
    dump('counterfactual.json',fresh)

if __name__=='__main__':main()
