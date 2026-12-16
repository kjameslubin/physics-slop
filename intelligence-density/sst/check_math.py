"""Independent checks of attention, gradient, Adam, and the two-sided projector."""
import argparse
import numpy as np
from qwen import MODEL, MATRICES, Weights, forward, Path, Tokenizer, positions
from experiment import Project, readout, adam_step

rng=np.random.default_rng(20261216)


def simple(x,w,h):
    # Explicit per-sequence, per-position, per-head reference with a complex rotation.
    f=np.power(1e6,-np.arange(h//2)/(h//2))
    def rms(z,scale):
        return z*scale/np.sqrt(z.dot(z)/len(z)+1e-6)
    def rotate(z,j,scale):
        r,s=np.split(rms(z,scale),2)
        t=(r+1j*s)*np.exp(1j*j*f)
        return np.r_[t.real,t.imag]
    answer=[]
    for seq in x:
        keys=[]
        values=[]
        result=[]
        for j,row in enumerate(seq):
            a=rms(row,w["input_layernorm"])
            q=w["q"]@a
            keys.append([rotate(z,j,w["k_norm"]) for z in (w["k"]@a).reshape(-1,h)])
            values.append((w["v"]@a).reshape(-1,h))
            outputs=[]
            for head,z in enumerate(q.reshape(-1,h)):
                query=rotate(z,j,w["q_norm"])
                score=np.array([query@r[head//2] for r in keys])/np.sqrt(h)
                weights=np.exp(score-score.max())
                outputs.append(sum(value[head//2]*p for value,p in zip(values,weights/weights.sum())))
            hidden=row+w["o"]@np.concatenate(outputs)
            a=rms(hidden,w["post_attention_layernorm"])
            z=w["gate"]@a
            result.append(hidden+w["down"]@((w["up"]@a)*z/(1+np.exp(-z))))
        answer.append(np.array(result))
    return np.asarray(answer)


def check_derivatives():
    h=4
    d=8
    shapes={"q":(16,8),"k":(8,8),"v":(8,8),"o":(8,16),"gate":(12,8),
            "up":(12,8),"down":(8,12)}
    w={k:rng.normal(size=shape)*.2 for k,shape in shapes.items()}
    for k in ("q_norm","k_norm","input_layernorm","post_attention_layernorm"):
        w[k]=rng.uniform(.7,1.2,size=h if len(k)==6 else d)
    x=rng.normal(size=(2,5,d))
    y,back=forward(x,w,track=True,head=h)
    np.testing.assert_allclose(y,simple(x,w,h),atol=2e-12,rtol=0)
    np.testing.assert_allclose(y[:,:3],forward(x[:,:3],w,head=h),atol=1e-12,rtol=0)
    norm=rng.uniform(.7,1.2,size=d)
    vocab=rng.normal(size=(23,d))*.2
    idx=np.array([[0,1,1],[2,3,4],[2,11,21]])
    _,dh=readout(y,idx,norm,vocab,True)
    grad=back(dh)
    errors=[]
    for k in MATRICES:
        v0=w[k]
        for _ in range(4):
            direction=rng.normal(size=v0.shape)
            eps=1e-5/np.linalg.norm(direction)
            def f(step):
                w[k]=v0+step*direction
                result=readout(forward(x,w,head=h),idx,norm,vocab)[0].mean()
                w[k]=v0
                return result
            diff=(f(eps)-f(-eps))/(2*eps)
            errors.append(abs(diff-np.sum(grad[k]*direction)))
    assert max(errors)<1e-7
    print("Causal reference and 28 directional derivatives passed. Max absolute error",max(errors))


def check_projection():
    for rows,cols in [(12,12),(27,12),(12,27)]:
        w=rng.normal(size=(rows,cols))
        u,s,vh=np.linalg.svd(w,full_matrices=False)
        v=vh.T
        for r in [.5,.9,.99]:
            k=int(r*min(rows,cols))
            proj=Project({"w":(u,v)},r)
            step=rng.normal(size=w.shape)
            out=proj("w",step)
            ref=(np.eye(rows)-u[:,:k]@u[:,:k].T)@step@(np.eye(cols)-v[:,:k]@v[:,:k].T)
            np.testing.assert_allclose(out,ref,atol=1e-12)
            np.testing.assert_allclose(proj("w",out),out,atol=1e-12)
            np.testing.assert_allclose((w+out)@v[:,:k],w@v[:,:k],atol=1e-12)
            np.testing.assert_allclose(u[:,:k].T@(w+out),u[:,:k].T@w,atol=1e-12)
    m=np.zeros((3,7))
    v=np.zeros_like(m)
    gs=[]
    for t in range(1,10):
        g=rng.normal(size=m.shape)
        gs.append(g)
        def avg(b):
            return sum(b**i*a for i,a in enumerate(gs[::-1]))*(1-b)/(1-b**t)
        mhat=avg(.9)
        vhat=sum(.999**i*a**2 for i,a in enumerate(gs[::-1]))*.001/(1-.999**t)
        np.testing.assert_allclose(adam_step(g,m,v,t),-1e-4*mhat/(np.sqrt(vhat)+1e-8),atol=1e-14)
    print("Rectangular and square projections and bias-corrected Adam passed.")


def check_preparation(cache,model):
    # Independent single-prompt run from embedding through 28 blocks.
    tok=Tokenizer.from_file(str(model/"tokenizer.json"))
    store=Weights(model)
    tok_ids=tok.encode("The capital of Italy is",add_special_tokens=False).ids
    c=store.get("model.embed_tokens")[tok_ids].astype(np.float64)[None]
    for i in range(27):
        c=simple(c,store.block(i),128)
    with np.load(cache/"contexts.npz") as f:
        fast=f["train_x"][0,:len(tok_ids)]
    rel=np.linalg.norm(c[0]-fast)/np.linalg.norm(c)
    assert rel<.001,rel
    c=simple(c,store.block(27),128)
    z=c[0,-1]
    z=z/np.sqrt((z*z).mean()+1e-6)*store.get("model.norm")
    y=store.get("lm_head")@z.astype(np.float32)
    assert tok.decode([int(np.argmax(y))])==" Rome"
    print("Independent 28-block run passed. Frozen-prefix relative error",rel)


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--cache",type=Path)
    parser.add_argument("--model",type=Path,default=MODEL)
    args=parser.parse_args()
    check_derivatives()
    check_projection()
    if args.cache:
        check_preparation(args.cache,args.model)
