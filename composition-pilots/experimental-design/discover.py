from grading import *
def block(job):
    seed,flip=job
    results=[]
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        rows=[q.demo(root/str(i),seed,i,flip) for i in range(8)]
        for i,s in enumerate(('current','config')):
            y=[q.label(row,s,'names') for row in rows[:6]]
            assert all([q.label(row,s,k) for row in rows[:6]]==y for k in q.TASKS)
            ps,r=beam([row[0] for row in rows],y)
            assert ps
            plans=prediction_bank(root/s,rows[0][0],ps,seed*100+i,flip)
            checks=[q.tests(root/(s+'test'+str(j)),seed+19003,j,flip) for j in range(24)]
            valid,arms=evaluation(plans,ps,checks,s,q.label,q.TASKS)
            results.append(dict(seed=seed,flip=flip,scope=s,search=r,valid=valid,arms=arms))
    return results
def replay(job):
    rows,candidates=job
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        d=q.demo(root/'demo',rows['seed'],0,rows['flip'])[0]
        ps=[vm.compile_words(PAIR,x) for x in rows['search']['programs']]
        where=focus(d,ps)
        probes=[mutate(root/str(i),d,where,seq) for i,seq in enumerate(candidates)]
        responses=[tuple(predict(nd,p) for p in ps) for nd in probes]
        # Reward separates predicted behaviors. Never score a candidate using
        # a test label, a hidden scope or which interpretation is correct.
        values,n=score(responses,True)
        return dict(values=values,classes=n,cost=cost([d]+probes))
def learn(rows,pool,file='memory.json'):
    seqs=[]
    for v in rows:
        seq=v['arms']['active']['info']['actions']
        if seq not in seqs:seqs.append(seq)
    records=list(pool.map(replay,[(v,seqs) for v in rows]))
    total=[sum(z['values'][j] for z in records) for j in range(len(seqs))]
    best=max(range(len(seqs)),key=lambda j:(total[j],-len(seqs[j])))
    result=dict(candidates=seqs,replay=records,credit=total,index=best,script=seqs[best])
    dump(file,result)
    print('saved',seqs[best],total)
if __name__=='__main__':
    e.lock()
    with ProcessPoolExecutor(max_workers=4) as pool:
        rows=sum(pool.map(block,[(s,b) for s in q.DRAWS for b in (False,True)]),[])
        report('discovery.json',rows)
        learn(rows,pool)
