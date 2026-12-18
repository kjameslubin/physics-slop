from imports import *
import inspect
def job(spec):
    tag,seed,flip=spec
    make={'layer-main':f.make,'layer-confirm':f.confirm.varied,'replication':f.cases}[tag]
    old=[v for v in f.read(tag+'.json')['rows'] if v['seed']==seed and v['flip']==flip]
    f.allocate.Lane.__init__=f.layer.init
    f.allocate.Lane.collect=f.layer.observe
    src=inspect.getsource(f.allocate.allocate)
    before='max(v[0],v[3],v[4],v[5])'
    assert src.count(before)==1
    ns=vars(f.allocate).copy()
    exec(src.replace(before,'max(v)'),ns)
    out=[]
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        rows=[make(root/str(i),seed,flip,i) for i in range(56)]
        stress=[f.stress.extra(root/('s'+str(i)),i,flip) for i in range(24)]
        ds=[x[0] for x in rows]
        for v in old:
            scope=v['scope'];name=v['task']
            labels=[f.reference(x,scope,name) for x in rows]
            r=ns['allocate'](ds[:8],labels[:6],'rule')
            c.grade_case(r,ds,labels,[(t[0],f.reference(t,scope,name)) for t in stress])
            learned=v['runs']['learn192' if tag=='replication' else 'learn']
            out.append(dict(tag=tag,seed=seed,flip=flip,name=name,scope=scope,max6=r,learn=learned['charge']))
    return out
if __name__=='__main__':
    f.seal()
    jobs=[(k,s,b) for k,seeds in [('layer-main',f.SEEDS),('layer-confirm',f.confirm.FRESH),('replication',f.DRAW)] for s in seeds for b in (False,True)]
    with ProcessPoolExecutor(max_workers=4) as pool:rows=sum(pool.map(job,jobs),[])
    totals={}
    for tag in dict.fromkeys(v['tag'] for v in rows):
        rr=[v for v in rows if v['tag']==tag]
        totals[tag]=[sum(v['max6']['charge'] for v in rr),sum(v['learn'] for v in rr)]
    for tag in ('fresh','duplicate','mirror'):
        data=c.read(tag)
        bymethod={k:sum(v['runs'][k]['charge'] for v in data['rows']) for k in data['rows'][0]['runs']}
        assert all(data['totals'][k]['charge']==z for k,z in bymethod.items())
        totals['review_table_'+tag]=bymethod
    print(totals)
    save('old.json',dict(totals=totals,rows=rows))
