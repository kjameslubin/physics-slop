"""Finite differences for both networks. Also check the order generator and limits."""
import numpy as np
import limits
from orders import orders, ITEMS, BAYS
from qwen import MATRICES, forward
from experiment import readout

rng=np.random.default_rng(13)


def difference(x,g,loss):
    direction=rng.normal(size=x.shape)
    direction/=np.linalg.norm(direction)
    eps=1e-5
    old=x.copy()
    x[:]=old+eps*direction
    a=loss()
    x[:]=old-eps*direction
    b=loss()
    x[:]=old
    return abs((a-b)/(2*eps)-(g*direction).sum())


def pair():
    def block():
        w={k:rng.normal(size=s)*.2 for k,s in zip(MATRICES,
            [(16,8),(8,8),(8,8),(8,16),(12,8),(12,8),(8,12)])}
        for k in ("q_norm","k_norm","input_layernorm","post_attention_layernorm"):
            w[k]=rng.uniform(.7,1.2,size=4 if len(k)==6 else 8)
        return w
    a,b=block(),block()
    x=rng.normal(size=(2,5,8))
    norm=rng.uniform(.7,1.2,size=8)
    vocab=rng.normal(size=(23,8))*.2
    idx=np.array([[0,1,1],[2,3,4],[2,11,21]])
    def loss():
        z=forward(forward(x,a,head=4),b,head=4)
        return readout(z,idx,norm,vocab)[0].mean()
    y,back1=forward(x,a,head=4,track=True,with_input_grad=True)
    z,back2=forward(y,b,head=4,track=True,with_input_grad=True)
    _,dz=readout(z,idx,norm,vocab,True)
    gb,dy=back2(dz)
    ga,dx=back1(dy)
    err=[difference(w[k],g[k],loss) for w,g in ((a,ga),(b,gb)) for k in MATRICES]
    err.append(difference(x,dx,loss))
    assert max(err)<1e-7
    print("Two-block derivatives including input, maximum absolute error",max(err))


def dense():
    w,basis,_,head,ch,data=limits.setup(101,True)
    limits.check_setup(w,basis,head,ch)
    z,y=data["train"][0]
    err=[]
    for name in ("tail","principal"):
        g=limits.gradients(w,head,ch[name],z,y)
        def loss():
            out=z@ch[name]
            for wi in w:
                out=out@wi.T
            return -limits.logprobs(out@head)[np.arange(len(y)),y].mean()
        err.extend(difference(wi,gi,loss) for wi,gi in zip(w,g))
    assert max(err)<1e-7
    print("Dense derivatives, maximum absolute error",max(err))


def splits():
    import re
    for repeat in (False,True):
        ids=[]
        for s,rows in orders(repeat).items():
            for q,a in rows:
                ids.extend(re.findall(r"\d+",q))
                assert any(word in q for word in ITEMS[s])
            for j in range(0,len(rows),16):
                assert sorted(ans for _,ans in rows[j:j+16])==sorted(list(BAYS.values())*4)
        assert len(set(ids))==len(ids)==768
    print("Disjoint IDs, separate item pools and balanced minibatches passed.")


if __name__=="__main__":
    pair()
    dense()
    splits()
