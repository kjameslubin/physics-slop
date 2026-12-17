"""A second, separately planned test of a factorized statement and question reader."""
from score import *
MORE=[('Yesterday @ shipped the ITEM to @.',0), ('Yesterday @ collected the ITEM from @.',1),
      ('Yesterday @ gave @ the ITEM.',0), ('Yesterday @ was given the ITEM by @.',1),
      ('The ITEM went from @ to @.',0), ('The ITEM came to @ from @.',1)]
Q=ASK+(('Who sent it?','Who received it?'),)
def fresh_boards():
    rng=np.random.default_rng(87116)
    keys,y=readvision()[1]
    used={i for b in get('test.json') for i in b['source']+b['gallery']}
    used.update(i for b in get('identity.json') for i in b['source'])
    pools=[list(rng.permutation([i for i in range(8000) if i not in used and y[i]==k])) for k in range(10)]
    out=[]
    for j in range(30):
        order=rng.permutation(10)
        for a in range(10):
            c=rng.permutation(order[(a+np.arange(4))%10])
            src=[int(pools[k].pop()) for k in c]
            gallery=[int(pools[k].pop()) for k in c]
            perm=rng.permutation(4)
            aliases=rng.choice(NAMES[1],4,replace=False).tolist()
            pair=rng.choice(4,2,replace=False).tolist()
            board=dict(id=len(out),source=src,gallery=[gallery[k] for k in perm],aliases=aliases,pair=pair,
                       correct=np.argsort(perm)[pair].tolist(),prompts=[])
            for fam,forms in enumerate((BASE,NOVEL,MORE)):
                idx=len(out)%len(forms)
                form,sender=forms[idx]
                sentence=form.replace('ITEM',str(rng.choice(ITEMS[int(fam!=0)])))
                u,v,w=sentence.split('@')
                sentence=u+aliases[pair[0]]+v+aliases[pair[1]]+w
                for h,quest in enumerate(Q[fam]):
                    board['prompts'].append(dict(question=sentence+' '+quest+' Answer:',mention=sender^h,pattern=idx))
            out.append(board)
    picked=[i for b in out for i in b['source']+b['gallery']]
    assert len(set(picked))==2400 and not used.intersection(picked)
    return out
def features(m,boards,keys,mode):
    if mode=='photo':
        e=m.E[[m.vocab['Ġ'+name] for name in NAMES[0]]]
        mu=e.mean(0)
        radius=np.linalg.norm(e-mu,axis=-1).mean()
        W=projection_matrix(47)
        assert np.max(abs(W@W.T-np.eye(len(W))))<2e-5
        photo=mu+radius*(keys@W)
    groups=defaultdict(list)
    for b in boards:
        for j,p in enumerate(b['prompts'][::2]):
            s=p['question'].split('?')[0].split('. ')[0]+'.'
            ids=m.ids(s)
            loc=[ids.index(m.vocab['Ġ'+b['aliases'][u]]) for u in b['pair']]
            groups[len(ids)].append((b['id'],j,ids,loc,[b['source'][v] for v in b['pair']]))
    x=np.empty((len(boards),len(boards[0]['prompts'])//2,3456),'f')
    for group in groups.values():
        for ix in range(0,len(group),32):
            bi,pj,ids,loc,images=map(np.array,zip(*group[ix:ix+32]))
            h=m.E[ids].copy()
            at=(np.arange(len(h))[:,None],loc)
            if mode=='photo':h[at]=photo[images]
            if mode=='blank':h[at]=m.E[m.vocab['Ġperson']]
            cap=[]
            m.forward(h,loc,cap)
            x[bi,pj]=np.column_stack(cap)
    assert np.isfinite(x).all()
    return x
def kernel(tr,te):
    mu=tr.mean(0)
    def norm(x):
        z=(x-mu).astype('d')
        return z/np.maximum(np.linalg.norm(z,axis=-1,keepdims=True),1e-9)
    return norm(te)@norm(tr).T
def evaluate():
    t=time.perf_counter()
    trainset=get('train.json')
    testset=fresh_boards()
    save('reader-test.json',testset)
    m=Model()
    (a,_),(b,_)=readvision()
    x=features(m,trainset,a,'name')[:,0,:]
    q=[]
    for pair in Q:
        for prompt in pair:
            cap=[]
            m.forward(m.E[m.ids(prompt)][None].copy(),np.array([[0,1]]),cap)
            q.append(np.column_stack(cap)[0])
    q=np.array(q)
    qsim=kernel(q[:2],q)
    # The 512-example Gram matrix has an exact Kronecker product structure.
    gram=np.kron(kernel(x,x),qsim[:2])
    labels=(1-2*truth(trainset)).ravel()
    alpha=np.linalg.solve(gram+.1*np.eye(len(gram)),labels).reshape(-1,2)
    save('question-similarity.json',qsim.tolist())
    np.savez(ROOT/'reader.npz',statements=x,questions=q[:2],alpha=alpha)
    print('calibration',time.perf_counter()-t,flush=True)
    y=truth(testset).reshape(-1,3,2)
    r=np.arange(len(y))[:,None,None]
    links=match(b,testset).argmax(-1)
    gold=np.array([b['correct'] for b in testset])
    target=gold[r,y]
    out={'visual':summary(links==gold),'paired_random_role_expectation_pct':round(50*float(np.mean((links==gold).all(1)|(links==gold[:,::-1]).all(1))),3)}
    w=np.load(ROOT/'pointer.npz')['names']
    arrays={'target':target,'links':links,'gold':gold,'y':y}
    def assess(z):
        ans=links[r,z]
        return dict(role_both=[summary((z==y)[:,k])['joint_pct'] for k in range(3)],
                    joint=[summary((ans==target)[:,k]) for k in range(3)])
    for mode in ('name','photo','blank'):
        s=features(m,testset,b,mode)
        pred=kernel(x,s)@alpha@qsim.T
        ptrs=(pred.reshape(len(y),3,3,2)<0).astype(int)
        arrays[mode]=ptrs
        out[mode]=[assess(ptrs[:,:,k,:]) for k in range(3)]
        print('encoded',mode,round(time.perf_counter()-t,2),flush=True)
    orig,_=encode(m,testset,b,'name')
    old=(orig@w[:-1]+w[-1]<0).astype(int).reshape(-1,3,2)
    out['old']=assess(old)
    arrays['old']=old
    out['comparisons']={}
    for m1,m2 in [('name','photo'),('name','blank'),('name','old')]:
        for j in range(3):
            def hit(mode):
                pred=arrays[mode]
                pp=pred[:,j,j] if mode!='old' else pred[:,j]
                return links[np.arange(len(pp))[:,None],pp]==target[:,j]
            out['comparisons'][f'{m1}-{m2}-{j}']=compare(hit(m1),hit(m2))
    out['seconds']=time.perf_counter()-t
    np.savez(ROOT/'reader-outputs.npz',**arrays)
    save('reader-results.json',out)
    print('upper',out['visual'],'null',out['paired_random_role_expectation_pct'])
    for mode in ['name','photo','blank']:
        print(mode,[[a['joint_pct'] for a in row['joint']] for row in out[mode]])
    print(out['old'])
if __name__=='__main__':evaluate()
