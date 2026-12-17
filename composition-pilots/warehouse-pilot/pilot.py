"""Score the three conditions in plan.md. Use no solver labels during search."""
from learn import HOME,SEEDS,ACTIONS,move,unpack,focus,infer,readmodel,np,json,time
from warehouse import replay
import csv,heapq

BUDGET=1000
METHODS=('single','routine','rollout')

def search(start,goals,walls,params,tokens,method,budget=BUDGET):
    pair=focus(start,goals)
    queue=[(*pair[:2],0,start,(),pair)]
    seen={start}
    calls=expanded=nn_calls=tries=0
    def report(plan=None):
        path=''.join(plan or ())
        return dict(solved=int(plan is not None),calls=calls,expanded=expanded,nn_calls=nn_calls,
                    tries=tries,n_moves=len(path),path=path,plan=' '.join(plan or ()))
    while queue and calls<budget:
        _,_,_,s,prefix,pair=heapq.heappop(queue)
        expanded+=1
        if method=='fixed':
            ordered=list(ACTIONS)
        else:
            z=infer(s,walls,pair,params)
            nn_calls+=1
            ordered=[ACTIONS[i] for i in sorted(range(3),key=z.__getitem__,reverse=True)]
        if method not in ('single','fixed'):
            proposal=tokens[z[3:].argmax()]
            if len(proposal)>1:
                tries+=1
                ordered.insert(0,proposal)
        for option in ordered:
            state=s
            text=''
            for i,action in enumerate(option):
                if calls==budget: return report()
                if len(option)>1 and method=='rollout':
                    if i:
                        scores=infer(state,walls,focus(state,goals),params)
                        nn_calls+=1
                    else: scores=z
                    action=ACTIONS[scores[:3].argmax()]
                state=move(state,action,walls)
                calls+=1
                text+=action
                if state is None: break
                if state[2]==goals: return report(prefix+(text,))
            if state is None or state in seen: continue
            seen.add(state)
            pair2=focus(state,goals)
            heapq.heappush(queue,(*pair2[:2],len(seen),state,prefix+(text,),pair2))
    return report()

def run(data,seeds,methods,output,solver=search):
    tokens=json.loads((HOME/'training.json').read_text())['tokens']
    records=[]
    for j,seed in enumerate(seeds):
        params=readmodel(seed)
        for m in methods: solver(*unpack(data[0]),params,tokens,m)
        for row in data:
            args=unpack(row)
            offset=(row['id']+j)%len(methods)
            for method in methods[offset:]+methods[:offset]:
                t=time.perf_counter()
                result=solver(*args,params,tokens,method)
                elapsed=time.perf_counter()-t
                if result['solved']:
                    replay(row,result['path'])
                    assert result['n_moves']>=row['shortest']
                assert result['calls']<=BUDGET
                records.append(dict(puzzle=row['id'],seed=seed,method=method,
                              **result,shortest=row['shortest'],seconds=round(elapsed,8)))
        print(seed,{m:sum(r['solved'] for r in records if r['seed']==seed and r['method']==m) for m in methods},flush=True)
    with (HOME/output).open('w',newline='') as f:
        writer=csv.DictWriter(f,fieldnames=records[0].keys())
        writer.writeheader()
        writer.writerows(records)

if __name__=='__main__':
    data=json.loads((HOME/'test.json').read_text())
    run(data,SEEDS,METHODS,'scores.csv')
