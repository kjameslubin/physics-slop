"""Cross-check the batched path against an independent unbatched attention implementation."""
from cases import *
from score import load
def slow(m,h,slots):
    def ln(z,w):
        return w*(z/np.sqrt(1e-5+(z**2).mean(-1,keepdims=True)))
    n=len(h)
    angle=np.arange(n)[:,None]*100000.**(-np.arange(0,64,2)/64)
    cos=np.cos(angle).astype('f')
    sin=np.sin(angle).astype('f')
    def rotate(q):
        x,y=q[:,:32],q[:,32:]
        return np.hstack((x*cos-y*sin,y*cos+x*sin))
    heads=[]
    for w,qkv,out,v,gu,down in m.layers:
        wq,wk,wv=np.split(qkv,[576,768],axis=1)
        hn=ln(h,w)
        outheads=[]
        for j in range(9):
            ix=j//3
            q=rotate(hn@wq[:,j*64:j*64+64])
            k=rotate(hn@wk[:,ix*64:ix*64+64])
            val=hn@wv[:,ix*64:ix*64+64]
            att=q@k.T/8
            att[np.triu_indices(n,1)]=-np.inf
            e=np.exp(att-att.max(1,keepdims=True))
            e/=e.sum(1,keepdims=True)
            heads.append(e[-1,slots[0]]-e[-1,slots[1]])
            outheads.append(e@val)
        h=h+np.hstack(outheads)@out
        z=ln(h,v)
        a=z@gu[:,:1536]
        b=z@gu[:,1536:]
        with np.errstate(over='ignore'):
            h=h+((a*b)/(1+np.exp(-a)))@down
    return np.array(heads),ln(h,m.w['model.norm.weight'])[-1]
if __name__=='__main__':
    m=Model()
    ids=m.ids('The capital of France is')
    hidden,_=m.forward(m.E[ids][None].copy(),np.array([[0,1]]))
    assert m.inv[(hidden[0]@m.E.T).argmax()]=='ĠParis'
    te=get('test.json')
    keys=readvision()[1][0]
    w=np.load(ROOT/'pointer.npz')['names']
    saveout={}
    for mode in ('name','photo','blank'):
        orig,z=load('test',mode)
        checks=[dict(te[i],id=j) for j,i in enumerate(range(4,600,25))]
        new,raw=encode(m,checks,keys,mode)
        diff=float(np.max(np.abs(orig[4::25]-new)))
        flips=int(np.sum(((orig[4::25]@w[:-1]+w[-1])<0)!=((new@w[:-1]+w[-1])<0)))
        saveout[mode]=dict(max_attention_difference=diff,pointer_disagreements=flips,rows=len(checks)*4)
        assert flips==0 and diff<.001
    errors=[]
    for i in [0,105,240,300,500,599]:
        b=te[i]
        for j in [0,3]:
            ids=m.ids(b['prompts'][j]['question'])
            loc=[ids.index(m.vocab['Ġ'+b['aliases'][u]]) for u in b['pair']]
            a,_=slow(m,m.E[ids],loc)
            errors.append(float(np.max(abs(a-load('test','name')[0][i,j]))))
    saveout['separate_head_max_error']=max(errors)
    assert max(errors)<.001
    save('checks.json',saveout)
    print(saveout)
