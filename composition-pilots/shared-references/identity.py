from pictures import *
from score import summary,truth
def build():
    rng=np.random.default_rng(762)
    keys,y=readvision()[1]
    original=get('test.json')
    used=set(t for b in original for t in b['gallery']+b['source'])
    groups=[a.tolist() for k in range(10) for a in rng.permutation([i for i in range(8000) if i not in used and y[i]==k])[:40].reshape(10,4)]
    rng.shuffle(groups)
    # New boards using the same grammar and name pools as the main test.
    te=[]
    for i,group in enumerate(groups):
        pair=rng.choice(4,2,replace=False).tolist()
        perm=rng.permutation(4)
        aliases=rng.choice(NAMES[1],4,replace=False).tolist()
        prompts=[]
        for fam,forms in enumerate((BASE,NOVEL)):
            form,sender=forms[i%len(forms)]
            a,b,c=form.replace('ITEM',str(rng.choice(ITEMS[fam]))).split('@')
            line=a+aliases[pair[0]]+b+aliases[pair[1]]+c
            for j,question in enumerate(ASK[fam]):
                prompts.append(dict(question=line+' '+question+' Answer:',mention=int(sender^j)))
        te.append(dict(id=i,source=group,pair=pair,aliases=aliases,gallery=[group[j] for j in perm],
                       correct=np.argsort(perm)[pair].tolist(),prompts=prompts))
    save('identity.json',te)
    images=pictures()
    ids=np.array(groups).ravel()
    assert not used.intersection(ids) and len(set(ids))==400
    frozen=Vision()
    mu,cache=cached()
    pics=[picture(images[j]) for j in ids]
    mod=[change(a) for a in pics]
    def compute(samples):
        return np.concatenate([frozen.encode(samples[i:i+8]) for i in range(0,len(samples),8)])
    t=time.perf_counter()
    checks=(unit(compute(pics)-mu)*unit(cache[ids]-mu)).sum(-1)
    print('validation',checks.min(),checks.mean(),flush=True)
    assert checks.min()>.999
    h=unit(compute(mod)-mu)
    elapsed=time.perf_counter()-t
    def pixels(inputs):
        z=np.stack([np.asarray(a.resize((12,12)),dtype='f').ravel() for a in inputs])
        return unit(z-z.mean(1,keepdims=True))
    x,_=encode(Model(),te,keys,'name')
    w=np.load(ROOT/'pointer.npz')['names']
    roles=(x@w[:-1]+w[-1]<0).astype(int)
    np.savez(ROOT/'identity-keys.npz',ids=ids,transformed=h,roles=roles,checks=checks)
    r=np.arange(100)[:,None]
    pair=np.array([b['pair'] for b in te])
    order=np.array([[b['source'].index(k) for k in b['gallery']] for b in te])
    gold=np.array([b['correct'] for b in te])
    target=gold[r,truth(te)]
    result={'revision':frozen.revision,'min_cosine':float(checks.min()),'mean_cosine':float(checks.mean()),'seconds':elapsed}
    for name,a,b in [('dino',keys[ids],h),('pixels',pixels(pics),pixels(mod))]:
        left=a.reshape(100,4,-1)[r,pair]
        right=b.reshape(100,4,-1)[r,order]
        links=(left@right.transpose(0,2,1)).argmax(-1)
        answer=links[r,roles]
        swapped=links[r,1-roles]
        result[name]=dict(vision=summary(links==gold),new=summary(answer[:,2:]==target[:,2:]),
                     familiar=summary(answer[:,:2]==target[:,:2]),swap_change_pct=100*float((answer!=swapped).mean()))
        for i,ep in enumerate(te):
            ep[name]=dict(links=links[i].tolist(),output=answer[i].tolist(),swapped=swapped[i].tolist())
    save('identity.json',te)
    save('identity-results.json',result)
    print(result,flush=True)
if __name__=='__main__':build()
