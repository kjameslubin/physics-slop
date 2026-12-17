"""Final fixed evaluation. Reference lookup sees the full shuffled 1,024-record memory."""
from recall import *
def unseen():
    (_,labels),_=readvision()
    used={i for b in get('train.json') for i in b['source']+b['gallery']}
    with zipfile.ZipFile(FEATURES/'dino_trained_feats.pt') as z:
        x=np.frombuffer(z.read('dino_trained_feats/data/0'),'<f2').reshape(5000,6,384)[:,-1].astype('f')
    x=norm(x-x[sorted(used)].mean(0))
    rng=np.random.default_rng(90326)
    pools=[list(rng.permutation([k for k,v in enumerate(labels) if v==j and k not in used])) for j in range(10)]
    boards=[]
    for k in range(26):
        ordering=rng.permutation(10)
        for n in range(10):
            if len(boards)==256:break
            cats=rng.permutation(ordering[(n+np.arange(4))%10])
            src=[int(pools[j].pop()) for j in cats]
            dst=[int(pools[j].pop()) for j in cats]
            perm=rng.permutation(4)
            aliases=rng.choice(NAMES[1],4,replace=False).tolist()
            pair=rng.choice(4,2,replace=False).tolist()
            prompts=[]
            for j,forms in enumerate((BASE,MORE)):
                idx=len(boards)%len(forms)
                form,who=forms[idx]
                a,b,c=form.replace('ITEM',str(rng.choice(ITEMS[j]))).split('@')
                s=a+aliases[pair[0]]+b+aliases[pair[1]]+c
                prompts.extend(dict(question=s+' '+q+' Answer:',mention=who^i) for i,q in enumerate(Q[2*j]))
            boards.append(dict(id=len(boards),source=src,gallery=[dst[j] for j in perm],aliases=aliases,
                        pair=pair,correct=np.argsort(perm)[pair].tolist(),prompts=prompts))
    allids=[k for b in boards for k in b['source']+b['gallery']]
    assert len(set(allids))==2048 and used.isdisjoint(allids)
    return x,boards

def recover(context,query,bank,payload,gallery):
    # No original record indices or answer labels are arguments.
    with np.load(ROOT/'decoder.npz') as f:
        center=f['mean']
        pred=(context-f['bias'][0])@f['maps'][0]
    cos=norm(pred)@norm(bank-center).T
    sel=cos.argmax(-1)
    raw=(norm(context)@norm(bank).T).argmax(-1)
    back=len(bank)-1-(norm(pred)@norm(bank[::-1]-center).T).argmax(-1)
    assert np.array_equal(sel,back)
    with np.load(ROOT/'reader.npz') as f:
        T=f['questions']
        q=np.array(get('question-similarity.json'))[[0,1,4,5]]
        logits=kernel(f['statements'],query)@f['alpha']@q.T
        role=(logits<0).astype(int)
    best=(payload[sel]@gallery.transpose(0,2,1)).argmax(-1)
    broken=(np.roll(payload,1,axis=0)[sel]@gallery.transpose(0,2,1)).argmax(-1)
    return dict(raw=raw,sel=sel,role=role,correct_order=best,broken=broken,
                scores=cos.max(-1),second=np.partition(cos,-2,axis=-1)[:,:,-2])
def interval(mask):
    joint=mask.all(1).astype(int)
    rng=np.random.default_rng(2049)
    cuts=np.percentile(joint[rng.integers(len(joint),size=(10000,len(joint)))].mean(1)*100,[2.5,97.5])
    # Wilson avoids a degenerate interval when all cases succeed.
    z=1.959964
    p=joint.mean(); n=len(joint)
    c=(p+z*z/(2*n))/(1+z*z/n)
    a=z*np.sqrt((p*(1-p)+z*z/(4*n))/n)/(1+z*z/n)
    return dict(**summary(mask),wilson_pct=np.round(100*np.array([c-a,c+a]),2).tolist(),bootstrap=cuts.round(2).tolist())
def main():
    start=time.perf_counter()
    keys,boards=unseen()
    save('confirm-boards.json',boards)
    m=Model()
    order=np.random.default_rng(9273).permutation(1024)
    source=np.array([b['source'] for b in boards])
    payload=keys[source.ravel()[order]]
    gallery=keys[np.array([b['gallery'] for b in boards])]
    records={}
    answers={'order':order}
    for mode in ('photo','random'):
        fm=[dict(b,prompts=b['prompts'][:2]) for b in boards]
        novel=[dict(b,prompts=b['prompts'][2:]) for b in boards]
        for split,batch in [('familiar',fm),('unseen',novel)]:
            bank,hidden,query=render(m,batch,keys,mode,keyseed=53287,projection=65119)
            bank=bank.reshape(1024,576)[order]
            out=recover(hidden[:,0],query,bank,payload,gallery)
            n=len(boards)
            rows=np.arange(n)[:,None]
            pair=np.array([b['pair'] for b in boards])
            gold=np.array([b['correct'] for b in boards])
            target=np.argsort(order)[4*rows+pair]
            copy=(norm(bank[target])@norm(bank).T).argmax(-1)
            assert np.array_equal(copy,target)
            answer=gold[rows,truth(batch)]
            original=(payload[copy]@gallery.transpose(0,2,1)).argmax(-1)
            rec={'decode':interval(out['sel']==target),'raw':interval(out['raw']==target),
                 'copy':interval(copy==target),'exact_role_and_key':interval(original==gold)}
            for j,qn in enumerate(['usual_question','new_question']):
                role=out['role'][:,2*j:2*j+2]
                pred=out['correct_order'][rows,role]
                shifted=out['broken'][rows,role]
                copied=original[rows,role]
                rawpred=(payload[out['raw']]@gallery.transpose(0,2,1)).argmax(-1)[rows,role]
                rec[qn]=dict(roles=interval(role==truth(batch)),end_to_end=interval(pred==answer),
                    broken=interval(shifted==answer),copy=interval(copied==answer),
                    raw=interval(rawpred==answer),vs_raw=compare(pred==answer,rawpred==answer))
            prefix=mode+'_'+split
            for field,data in out.items():answers[prefix+'_'+field]=data
            answers[prefix+'_target']=target
            records[prefix]=rec
            print(prefix,'retrieval raw/learned',rec['raw']['joint'],rec['decode']['joint'],
                  'roles/full/broken',*[rec['usual_question'][q]['joint'] for q in ('roles','end_to_end','broken')],
                  'new question',rec['new_question']['end_to_end']['joint'],flush=True)
    records['seconds']=time.perf_counter()-start
    save('confirm-results.json',records)
    np.savez(ROOT/'confirm-outputs.npz',**answers)
if __name__=='__main__':main()
