"""Recover references by similarity. No mention-to-photo index reaches the decoder."""
from reader import *
def norm(x):
    return x/np.maximum(1e-9,np.linalg.norm(x,axis=-1,keepdims=True))

def last_boards(labels):
    used={i for split in ('test','reader-test','identity') for b in get(split+'.json') for i in b['source']+b['gallery']}
    assert len(used)==7600
    rng=np.random.default_rng(415)
    pools=[list(rng.permutation([k for k,v in enumerate(labels) if v==j and k not in used])) for j in range(10)]
    assert all(len(p)==40 for p in pools)
    out=[]
    for k in range(5):
        ordering=rng.permutation(10)
        for n in range(10):
            cats=rng.permutation(ordering[(n+np.arange(4))%10])
            src=[int(pools[j].pop()) for j in cats]
            dst=[int(pools[j].pop()) for j in cats]
            perm=rng.permutation(4)
            aliases=rng.choice(NAMES[1],4,replace=False).tolist()
            pair=rng.choice(4,2,replace=False).tolist()
            idx=len(out)%len(BASE)
            form,who=BASE[idx]
            a,b,c=form.replace('ITEM',str(rng.choice(ITEMS[0]))).split('@')
            s=a+aliases[pair[0]]+b+aliases[pair[1]]+c
            ps=[dict(question=s+' '+q+' Answer:',mention=who^i) for i,q in enumerate(ASK[0])]
            out.append(dict(id=len(out),source=src,gallery=[dst[j] for j in perm],aliases=aliases,
                            pair=pair,correct=np.argsort(perm)[pair].tolist(),prompts=ps))
    return out

def render(m,boards,keys,mode,keyseed=2013,projection=47):
    seed=np.random.default_rng(keyseed)
    e=m.E[[m.vocab['Ġ'+n] for n in NAMES[0]]]
    mu=e.mean(0)
    radius=np.linalg.norm(e-mu,axis=-1).mean()
    n=len(boards)
    src=np.array([b['source'] for b in boards])
    if mode=='photo':
        W=projection_matrix(projection)
        assert np.max(abs(W@W.T-np.eye(len(W))))<2e-5
        bank=mu+radius*(keys[src]@W)
    if mode=='random':
        bank=mu+radius*norm(seed.normal(size=(n,4,576)).astype('f'))
    if mode=='name':
        bank=m.E[np.array([[m.vocab['Ġ'+v] for v in b['aliases']] for b in boards])]
    if mode=='blank':
        bank=np.broadcast_to(m.E[m.vocab['Ġperson']],(n,4,576)).copy()
    grouped=defaultdict(list)
    for b in boards:
        text=b['prompts'][0]['question'].split('. ')[0]+'.'
        ids=m.ids(text)
        loc=[ids.index(m.vocab['Ġ'+b['aliases'][j]]) for j in b['pair']]
        grouped[len(ids)].append((b['id'],ids,loc,b['pair']))
    states=np.empty((n,4,2,576),'f')
    stmt=np.empty((n,3456),'f')
    for group in grouped.values():
        for i in range(0,len(group),32):
            ix,ids,loc,pair=map(np.array,zip(*group[i:i+32]))
            h=m.E[ids].copy()
            h[np.arange(len(ix))[:,None],loc]=bank[ix[:,None],pair]
            vecs=[];positions=[]
            m.forward(h,loc,vecs,positions)
            states[ix]=np.stack(positions,axis=1)
            stmt[ix]=np.column_stack(vecs)
    return bank,states,stmt

def decode(bank,values,states,stmt,options):
    with np.load(ROOT/'reader.npz') as reader:
        q=reader['questions']
        roles=(kernel(reader['statements'],stmt)@reader['alpha']@kernel(q,q).T<0).astype(int)
    similarity=norm(states)@norm(bank).transpose(0,2,1)[:,None]
    sel=similarity.argmax(-1)
    scores=values@options.transpose(0,2,1)
    matched=scores.argmax(-1)
    r=np.arange(len(bank))[:,None]
    out=[]
    for k in range(4):
        selected=sel[:,k][r,roles]
        out.append(matched[r,selected])
    return roles,sel,np.stack(out,axis=1)

def run(m,keys,boards,name):
    n=len(boards)
    r=np.arange(n)[:,None]
    targets=np.array([b['correct'] for b in boards])[r,truth(boards)[:,:2]]
    src=np.array([b['source'] for b in boards])
    gallery=keys[np.array([b['gallery'] for b in boards])]
    order=np.stack([v.permutation(4) for v in [np.random.default_rng(i+428) for i in range(n)]])
    result={}
    outputs=dict(order=order,targets=targets)
    for mode in ('name','photo','random','blank'):
        bank,states,stmt=render(m,boards,keys,mode)
        newbank=bank[r,order]
        vals=keys[src[r,order]]
        roles,sel,ans=decode(newbank,vals,states,stmt,gallery)
        _,_,bad=decode(newbank,np.roll(vals,1,axis=1),states,stmt,gallery)
        _,_,rev=decode(newbank[:,::-1],vals[:,::-1],states,stmt,gallery)
        actual=np.argsort(order)[r,np.array([b['pair'] for b in boards])]
        outputs[mode]=ans
        outputs[mode+'_selected']=sel
        outputs[mode+'_roles']=roles
        outputs[mode+'_shifted']=bad
        outputs[mode+'_rev']=rev
        result[mode]={'role':summary(roles==truth(boards)[:,:2]),'layers':{}}
        for j,block in enumerate((6,15,24,30)):
            result[mode]['layers'][block]=dict(both=summary(ans[:,j]==targets),retrieval=summary(sel[:,j]==actual),
                broken=summary(bad[:,j]==targets),stable_pairs=int((ans[:,j]==rev[:,j]).all(1).sum()))
    result['paired']={mode:compare(outputs['random'][:,0]==targets,outputs[mode][:,0]==targets) for mode in ('name','photo','blank','random_shifted')}
    save(name+'-results.json',result)
    np.savez(ROOT/(name+'-outputs.npz'),**outputs)
    for a in ['name','photo','random','blank']:
        print(name,a,result[a]['role']['joint'],[(v['retrieval']['joint'],v['both']['joint'],v['broken']['joint']) for v in result[a]['layers'].values()],flush=True)
if __name__=='__main__':
    keys,y=readvision()[1]
    b=last_boards(y)
    save('fresh.json',b)
    m=Model()
    run(m,keys,b,'fresh')
    run(m,keys,get('reader-test.json'),'diagnostic')
