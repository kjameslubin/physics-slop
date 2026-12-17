"""Exploratory recovery of arbitrary input keys from contextual hidden states."""
from recall import *
def fit(m,keys):
    boards=get('train.json')
    bank,states,_=render(m,boards,keys,'random',keyseed=52497)
    ix=np.array([b['pair'] for b in boards])
    mean=m.E[[m.vocab['Ġ'+n] for n in NAMES[0]]].mean(0)
    labels=(bank[np.arange(len(boards))[:,None],ix]-mean).reshape(-1,576).astype('d')
    models=[]
    for j in range(4):
        raw=states[:,j].reshape(-1,576).astype('d')
        bias=raw.mean(0)
        inp=raw-bias
        gram=inp@inp.T
        alpha=np.linalg.solve(gram+np.eye(len(raw))*.1*np.trace(gram)/len(raw),labels)
        mat=inp.T@alpha
        models.append((bias,mat))
    np.savez(ROOT/'decoder.npz',mean=mean,bias=np.stack([x[0] for x in models]),maps=np.stack([x[1] for x in models]))
    return mean,models
def experiment(m,keys,boards,split,mean,models):
    n=len(boards)
    r=np.arange(n)[:,None]
    roles=truth(boards)[:,:2]
    goal=np.array([b['correct'] for b in boards])
    target=goal[r,roles]
    src=np.array([b['source'] for b in boards])
    gallery=keys[np.array([b['gallery'] for b in boards])]
    with np.load(ROOT/(split+'-outputs.npz')) as audit:
        order=audit['order']
    ids=np.array([b['pair'] for b in boards])
    actual=np.argsort(order)[r,ids]
    res={}
    arrays={'order':order,'target':target,'actual':actual}
    for mode in ('name','photo','random','blank'):
        bank,states,stmt=render(m,boards,keys,mode)
        values=keys[src[r,order]]
        reg=bank[r,order]
        centered=reg-mean
        chan=bank[r,ids]-mean
        shifted=np.roll(values,1,axis=1)
        role,_,baseline=decode(reg,values,states,stmt,gallery)
        with np.load(ROOT/(split+'-outputs.npz')) as audit:
            assert np.array_equal(audit[mode],baseline)
            assert np.array_equal(audit[mode+'_roles'],role)
        res[mode]={}
        arrays[mode+'_role']=role
        cm=states-np.stack([p[0] for p in models])[None,:,None,:]
        estimates=np.stack([cm[:,j]@models[j][1] for j in range(4)],axis=1)
        for method,z,b in [('raw',states,reg),('center',cm,centered),('fit',estimates,centered),('copy',np.repeat(chan[:,None],4,axis=1),centered)]:
            _,sel,ans=decode(b,values,z,stmt,gallery)
            _,_,broken=decode(b,shifted,z,stmt,gallery)
            _,_,rev=decode(b[:,::-1],values[:,::-1],z,stmt,gallery)
            lab=mode+'_'+method
            arrays[lab]=ans
            arrays[lab+'_retrieved']=sel
            arrays[lab+'_broken']=broken
            scores=[]
            for j,layer in enumerate((6,15,24,30)):
                scores.append(dict(layer=layer,correct=summary(ans[:,j]==target),
                 retrieval=summary(sel[:,j]==actual),broken=summary(broken[:,j]==target),
                 reordered_identical=int(np.sum((ans[:,j]==rev[:,j]).all(1)))))
            res[mode][method]=scores
        res[mode]['pairs']={mt:compare(arrays[mode+'_fit'][:,0]==target,arrays[mode+'_'+mt][:,0]==target)
                            for mt in ('raw','center','copy','fit_broken')}
        print(split,mode,[(key,v[0]['retrieval']['joint'],v[0]['correct']['joint'],v[0]['broken']['joint']) for key,v in res[mode].items() if key!='pairs'],flush=True)
        print('layers',[(w['retrieval']['joint'],w['correct']['joint']) for w in res[mode]['fit']],flush=True)
    save('repair-'+split+'.json',res)
    np.savez(ROOT/('repair-'+split+'.npz'),**arrays)
if __name__=='__main__':
    m=Model()
    (a,_),(b,_)=readvision()
    mean,models=fit(m,a)
    experiment(m,b,get('fresh.json'),'fresh',mean,models)
    experiment(m,b,get('reader-test.json'),'diagnostic',mean,models)
