"""Last-block Adam training. The model cache is only read. Nothing is downloaded."""
import argparse
import json
import time
import platform
from pathlib import Path
import numpy as np
import tokenizers
from qwen import Weights, MODEL, REV, MATRICES, SETS, rms, rms_grad, forward

STEPS=60
LR=1e-4
TARGET=.05
ARMS=["adam","sst99","random99_11","gradient99","both99","sst90",
      "random90_11","random99_22","random99_33","random90_22","random90_33"]


def basis_dict(cache):
    with np.load(cache/"bases.npz") as data:
        return {key:(data[key+"_u"],data[key+"_v"]) for key in MATRICES}


def random_basis(bases,seed):
    # Orthonormal frames from independent Gaussian matrices, paired across ranks.
    rng=np.random.default_rng(seed)
    def frame(shape):
        return np.linalg.qr(rng.standard_normal(shape,dtype=np.float32),mode="reduced")[0]
    return {key:(frame(u.shape),frame(v.shape)) for key,(u,v) in bases.items()}


class Project:
    """Keep the two-sided free block. Rectangular matrices include null directions."""
    def __init__(self,bases,fraction):
        self.bases=bases
        self.fraction=fraction

    def __call__(self,key,x):
        u,v=self.bases[key]
        k=int(self.fraction*min(x.shape))
        # Apply the smaller complement first. On the longer axis use I-P.
        if x.shape[0]==x.shape[1]:
            a=u[:,k:]
            b=v[:,k:]
            return (a@((a.T@x)@b))@b.T
        if x.shape[0]<x.shape[1]:
            a=u[:,k:]
            b=v[:,:k]
            z=a.T@x
            return a@(z-(z@b)@b.T)
        a=u[:,:k]
        b=v[:,k:]
        z=x@b
        return (z-a@(a.T@z))@b.T


def readout(h, idx, norm, vocab, back=False):
    """All logits, including vocabulary padding. Loss in nats per scored token."""
    i,j,y=idx
    row=np.arange(len(y))
    x=h[i,j]
    logits=rms(x,norm)@vocab.T
    logits-=logits.max(axis=-1,keepdims=True)
    # Return log probabilities directly for KL evaluation.
    logits-=np.log(np.exp(logits).sum(axis=-1,keepdims=True))
    nll=-logits[row,y]
    if not back:
        return nll,logits
    p=np.exp(logits)
    p[row,y]-=1
    dh=np.zeros_like(h)
    dh[i,j]=rms_grad((p@vocab)/len(y),x,norm)
    return float(nll.mean()),dh


def scalars(w,base,project):
    # Report the Frobenius norm and leakage of the actual cumulative change.
    norm2=leak2=0.
    pieces={}
    for key in MATRICES:
        delta=w[key]-base[key]
        forbidden=delta-project(key,delta)
        size=float(np.sum(delta*delta,dtype=np.float64))
        leak=float(np.sum(forbidden*forbidden,dtype=np.float64))
        pieces[key]=[size,leak]
        norm2+=size
        leak2+=leak
    return {"norm":norm2**.5,"leakage":(leak2/norm2)**.5 if norm2 else 0.,
            "squared_norms":[norm2,leak2],"per_matrix":pieces}


class Evaluator:
    def __init__(self,store,cache):
        self.w=store.block(27)
        self.norm=store.get("model.norm")
        self.vocab=store.get("lm_head")
        self.data={}
        with np.load(cache/"contexts.npz") as f:
            for k in SETS:
                self.data[k]=(f[k+"_x"],f[k+"_idx"])
        self.ref={}
        self.baseline=self.evaluate(self.w)

    def evaluate(self,w):
        report={}
        for key,(x,idx) in self.data.items():
            h=forward(x,w)
            nll,logp=readout(h,idx,self.norm,self.vocab)
            if key not in self.ref:
                self.ref[key]=logp
            base=self.ref[key]
            pred=logp.argmax(-1)
            KL=np.sum(np.exp(base)*(base-logp),axis=-1,dtype=np.float64)
            report[key]={
                "nll":float(nll.mean(dtype=np.float64)), "kl":float(KL.mean()),
                "correct":int((pred==idx[2]).sum()),"count":len(pred),
                "changed":int((pred!=base.argmax(-1)).sum()),
                "top_ids":pred.tolist(),"target_ids":idx[2].tolist(),
                "token_nll":nll.tolist(),"token_kl":KL.tolist(),
                "sentence":idx[0].tolist(),
            }
        return report


def adam_step(g,m,v,t,lr=LR):
    # Full Adam proposals. Zero weight decay, betas 0.9 and 0.999.
    m*=.9
    m+=.1*g
    v*=.999
    v+=.001*(g*g)
    scale=lr*((1-.999**t)**.5)/(1-.9**t)
    return -scale*m/(np.sqrt(v)+1e-8*((1-.999**t)**.5))


def brief(record):
    return {k:(round(v["nll"],5),v["correct"],v["count"],round(v["kl"],5))
            for k,v in record.items() if k in SETS}


def run_arm(arm,ev,bases,steps=STEPS,lr=LR,stop_on_match=False):
    start=time.monotonic()
    raw=arm.split("_")[0]
    fraction=.9 if raw.endswith("90") else .99
    if raw.startswith("random"):
        bases=random_basis(bases,int(arm.split("_")[1]))
    proj=Project(bases,fraction)
    before=raw.startswith(("gradient","both"))
    after=raw.startswith(("sst","random","both"))
    w={k:a.copy() for k,a in ev.w.items()}
    m={k:np.zeros_like(w[k]) for k in MATRICES}
    v={k:np.zeros_like(w[k]) for k in MATRICES}
    train,idx=ev.data["train"]
    loss=[]
    match=None
    def record(step):
        metrics=ev.evaluate(w)
        metrics["update"]=scalars(w,ev.w,proj)
        metrics["step"]=step
        return metrics
    for i in range(steps+1):
        out,backward=forward(train,w,track=True)
        nll,dout=readout(out,idx,ev.norm,ev.vocab,True)
        assert np.isfinite(nll)
        loss.append(nll)
        if i%15==0:
            print(arm,"step",i,"NLL",round(nll,6),"seconds",round(time.monotonic()-start,1),flush=True)
        if nll<=TARGET and match is None:
            match=record(i)
        if i==steps or (stop_on_match and match is not None):
            break
        grad=backward(dout)
        for k in MATRICES:
            g=proj(k,grad[k]) if before else grad[k]
            delta=adam_step(g,m[k],v[k],i+1,lr)
            if after:
                delta=proj(k,delta)
            w[k]+=delta
    final=match if match is not None and match["step"]==i else record(i)
    print(arm,brief(final),"leak",round(final["update"]["leakage"],6),
          "norm",round(final["update"]["norm"],5),flush=True)
    return {"arm":arm,"loss":loss,"matched":match,"final":final}


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("cache",type=Path)
    parser.add_argument("--model",type=Path,default=MODEL)
    parser.add_argument("--out",type=Path,default=Path("results"))
    parser.add_argument("--arms",nargs="+",choices=ARMS,default=ARMS)
    args=parser.parse_args()
    args.out.mkdir(exist_ok=True,parents=True)
    ev=Evaluator(Weights(args.model),args.cache)
    print("base",brief(ev.baseline),flush=True)
    bases=basis_dict(args.cache)
    baseline={"model":"Qwen/Qwen3-0.6B","revision":REV,"steps":STEPS,
              "lr":LR,"target":TARGET,"python":platform.python_version(),
              "numpy":np.__version__,"tokenizers":tokenizers.__version__,"baseline":ev.baseline}
    (args.out/"base.json").write_text(json.dumps(baseline,allow_nan=False)+"\n")
    for arm in args.arms:
        result=run_arm(arm,ev,bases)
        (args.out/(arm+".json")).write_text(json.dumps(result,allow_nan=False)+"\n")


if __name__=="__main__":
    main()
