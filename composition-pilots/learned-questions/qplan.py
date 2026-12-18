"""Select all prospective questions before requesting any seventh label."""
from core import *
from train import initial, vary, as_case, STEPS, STARTS

def banks():
    trained=read('bank.json')['bank']
    evolved=[decode(t['evolved']) for t in trained]
    order=sorted(range(STARTS),key=lambda k:-trained[k]['score'])
    drift=[]
    for i in range(STARTS):
        rng=random.Random(718113+i)
        x=initial(rng)
        assert record(as_case(x))==trained[i]['initial']
        for _ in range(STEPS):x=vary(x,rng)
        drift.append(as_case(x))
    return dict(learned=(evolved,order),blind=(drift,list(range(STARTS))))

def plan(demos,goals,options,w,seed,banks,fixed):
    six=fit(demos,goals,options,w)
    paths,cost=rivals(demos,goals,six,seed+107)
    start=time_ms()
    q=input_record(random.Random(seed+233),14)
    queries={'random':(q[0][:14],q[1]),'designed':fixed}
    overhead={'random':time_ms()-start,'designed':0.}
    selectors={}
    for name,(pool,order) in banks.items():
        start=time_ms()
        static=order[0] if name=='learned' else random.Random(seed+302).randrange(len(pool))
        queries[name]=pool[static]
        overhead[name]=time_ms()-start
        start=time_ms()
        # Tie preference is the same as the corresponding static control.
        priority=[static]+[i for i in order if i!=static]
        win,sel=choose(paths,pool,priority)
        mode=name+'_active'
        queries[mode]=pool[win]
        overhead[mode]=time_ms()-start
        sel['default']=static
        selectors[mode]=sel
    assert all(len(x[0])==14 for x in queries.values())
    return dict(six=six,paths=paths,edits=cost,selectors=selectors,overhead_ms=overhead),queries
