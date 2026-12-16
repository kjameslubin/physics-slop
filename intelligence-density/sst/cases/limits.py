"""Dense random coordinates, a known old classifier, two exact limits of SST."""
from pathlib import Path
import json
import sys
import numpy as np
from common import key
sys.path.insert(0,str(Path(__file__).resolve().parent.parent))
from experiment import adam_step, Project

D=128
RATES=(.0001,.0005,.002,.01,.04)
METHODS=("sft","sst90","sst99","refresh90","random90")
ALL_METHODS=METHODS
SEEDS=range(12)


def orth(rng):
    q,r=np.linalg.qr(rng.normal(size=(D,D)))
    return q*np.sign(np.diag(r))


def setup(seed,cue=False):
    rng=np.random.default_rng(39285+seed)
    q=[orth(rng) for _ in range(4)]
    # Columns 0:4 and 4:8 are protected even at 90%. Last four are free at 90%.
    s=np.linspace(1.2,.8,D)
    w=[(b*s)@a.T for a,b in zip(q,q[1:])]
    basis={i:(q[i+1],q[i]) for i in range(3)}
    random={i:(orth(rng),orth(rng)) for i in range(3)}
    A,B,C=(q[0][:,i:i+4].T for i in (0,4,D-4))
    head=5*sum(q[-1][:,i:i+4]/s[i:i+4]**3 for i in (0,4,D-4))
    channels={"old":A,"tail":-4*A+C,"principal":-3*B}
    if cue:
        channels["cue"]=q[0][:,8:12].T
        head+=5*q[-1][:,8:12]/s[8:12]**3
    def sample(n):
        y=np.tile(np.arange(4),n//4)
        rng.shuffle(y)
        z=np.eye(4)[y]-.25+rng.uniform(-.16,.16,(n,4))
        return z,y
    data={"train":[sample(64) for _ in range(60)],"dev":[sample(256) for _ in range(2)],
          "test":[sample(1024) for _ in range(2)]}
    return w,basis,random,head,channels,data


def action(w,head,channel):
    a=channel
    for p in w:
        a=a@p.T
    return a@head


def logprobs(scores):
    centered=scores-scores.max(-1,keepdims=True)
    return centered-np.log(np.exp(centered).sum(-1,keepdims=True))


def gradients(w,head,channel,z,y):
    # Factor the minibatch through its four coordinates. This is the exact
    # dense forward/backward pass, with no restriction on any weight update.
    h=[channel]
    for p in w:
        h.append(h[-1]@p.T)
    score=z@(h[-1]@head)
    g=np.exp(logprobs(score))
    g[np.arange(len(y)),y]-=1
    d=(z.T@g)@head.T/len(y)
    grad=[]
    for i in reversed(range(len(w))):
        grad.append(d.T@h[i])
        d=d@w[i]
    return grad[::-1]


def measure(w,head,ch,case,split):
    out={}
    for name,(z,y),group in zip(("old","new"),split,("old",case)):
        logits=z@action(w,head,ch[group])
        original=z
        if name=="old" and "cue" in ch:
            d=.6*(np.eye(4)[np.arange(len(y))%4]-.25)
            logits+=d@action(w,head,ch["cue"])
            original=z+d
        lp=logprobs(logits)
        out[name+"_acc"]=float((lp.argmax(1)==y).mean())
        out[name+"_loss"]=float(-lp[np.arange(len(y)),y].mean())
        if name=="old":
            ref=logprobs(5*original)
            assert np.all(ref.argmax(1)==y)
            out["old_kl"]=max(0.,float((np.exp(ref)*(ref-lp)).sum(1).mean()))
    return out


def check_setup(start,basis,head,ch):
    # Validate the initial logits and an explicit joint solution on the
    # entire four-dimensional input span. Change only the first matrix.
    for group,gain in [("old",5),("tail",-15),("principal",-15)]:
        np.testing.assert_allclose(action(start,head,ch[group]),gain*np.eye(4),atol=1e-11)
    for case,ii,factor in (("tail",D-4,5),("principal",4,-1/3)):
        u,v=basis[0]
        proj=v[:,ii:ii+4]@v[:,ii:ii+4].T
        w=[start[0]@(np.eye(D)+(factor-1)*proj)]+start[1:]
        for group in ["old",case]+(["cue"] if "cue" in ch else []):
            np.testing.assert_allclose(action(w,head,ch[group]),5*np.eye(4),atol=1e-11)
        if case=="tail":
            delta=w[0]-start[0]
            for f in ([.90,.99] if D==320 else [.90]):
                np.testing.assert_allclose(Project(basis,f)(0,delta),delta,atol=1e-12)


def fit(seed,cue=False):
    start,basis,random,head,ch,data=setup(seed,cue)
    check_setup(start,basis,head,ch)
    out=[]
    for case in ("tail","principal"):
        for method in METHODS:
            best=None
            rows=[]
            for lr in RATES:
                w=[p.copy() for p in start]
                m,v=[[np.zeros_like(p) for p in w] for _ in range(2)]
                frac=.99 if method=="sst99" else .90
                proj=Project(random if method=="random90" else basis,frac)
                for t,(z,y) in enumerate(data["train"],1):
                    grads=gradients(w,head,ch[case],z,y)
                    for i,g in enumerate(grads):
                        step=adam_step(g,m[i],v[i],t,lr)
                        w[i]+=step if method=="sft" else proj(i,step)
                    if method=="refresh90" and t%10==0 and t<60:
                        frames={}
                        for i,p in enumerate(w):
                            u,s,vh=np.linalg.svd(p)
                            frames[i]=(u,vh.T.copy())
                        proj=Project(frames,frac)
                    if t%5==0:
                        row=dict(lr=lr,step=t,**measure(w,head,ch,case,data["dev"]))
                        if method in ("sst90","sst99"):
                            assert row["old_acc"]==1 and row["old_kl"]<1e-10
                            if case=="principal":
                                assert row["new_acc"]==0
                                np.testing.assert_allclose(action(w,head,ch[case]),-15*np.eye(4),atol=1e-9)
                        if best is None or key(row)<key(best):
                            best=row
                            winner=[p.copy() for p in w]
                        rows.append(row)
            test=measure(winner,head,ch,case,data["test"])
            out.append(dict(case=case,seed=seed,method=method,validation=rows,chosen=best,test=test))
    return out


if __name__=="__main__":
    folder=Path(sys.argv[1])
    folder.mkdir(parents=True,exist_ok=True)
    for name in sys.argv[2:] or ["limits","cue","wide"]:
        assert name in ("limits","cue","wide")
        D=320 if name=="wide" else 128
        METHODS=ALL_METHODS[:3] if D==320 else ALL_METHODS
        results=[]
        for seed in SEEDS if name=="limits" else range(100,112):
            results.extend(fit(seed,name!="limits"))
            print(name,"paired draw",seed,flush=True)
        (folder/(name+".json")).write_text(json.dumps(results,allow_nan=False)+"\n")
