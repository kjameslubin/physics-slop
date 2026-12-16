"""Two-block Qwen3 supervised tuning, equal search budgets, fixed validation rule."""
from pathlib import Path
import json
import sys
import time
import numpy as np
from common import key
sys.path.insert(0,str(Path(__file__).resolve().parent.parent))
from qwen import MODEL, Weights, forward, MATRICES
from experiment import Project, readout, adam_step

RATES=(1e-5,5e-5,1e-4,5e-4)
METHODS={"sft":0,"sst90":.90,"sst99":.99}
EXTENDED=(1e-5,2e-5,5e-5,1e-4,2e-4,5e-4,1e-3)
TARGETS={"":.8}


def projectors(root):
    frames=[]
    for layer in (26,27):
        with np.load(root/f"basis{layer}.npz") as f:
            frames.append({name:(f[name+"u"],f[name+"v"]) for name in MATRICES})
    return {method:[Project(frac,r) if r else None for frac in frames] for method,r in METHODS.items()}


def double(x,pair):
    return forward(forward(x,pair[0]),pair[1])


def refresh(pair,fraction):
    frames=[]
    for w in pair:
        basis={}
        for k in MATRICES:
            u,s,vh=np.linalg.svd(w[k],full_matrices=False)
            assert np.linalg.norm((u*s)@vh-w[k])<1e-5*np.linalg.norm(w[k])
            basis[k]=(u,np.ascontiguousarray(vh.T))
        frames.append(Project(basis,fraction))
    return frames


def copy_pair(pair):
    return [{k:a.copy() for k,a in w.items()} for w in pair]


def load(root,part):
    with np.load(root/(part+".npz")) as f:
        return f["x"],f["idx"]


class Score:
    def __init__(self,store):
        self.norm=store.get("model.norm")
        self.vocab=store.get("lm_head")
        self.base=[store.block(i) for i in (26,27)]

    def train(self,x,idx,pair):
        y,grad0=forward(x,pair[0],track=True)
        z,grad1=forward(y,pair[1],track=True,with_input_grad=True)
        loss,dz=readout(z,idx,self.norm,self.vocab,True)
        g,dy=grad1(dz)
        return loss,(grad0(dy),g)

    def measure(self,pair,inputs):
        x,idx=inputs
        nll,logp=readout(double(x,pair),idx,self.norm,self.vocab)
        row={"hits":(logp.argmax(-1)==idx[2]).astype(int).tolist(),
             "pred":logp.argmax(-1).tolist(),"truth":idx[2].tolist(),
             "nll":nll.tolist(),"loss":float(nll.mean(dtype=np.float64))}
        row["acc"]=sum(row["hits"])/len(row["hits"])
        return row,logp

    def old(self,pair,inputs,reference):
        data,logp=self.measure(pair,inputs)
        kl=np.sum(np.exp(reference)*(reference-logp),axis=1,dtype=np.float64)
        data["token_kl"]=kl.tolist()
        data["kl"]=float(kl.mean())
        return data


def save(path,obj):
    path.write_text(json.dumps(obj,allow_nan=False)+"\n")


def fit(root,out,score):
    train,idx=load(root,"train")
    dev=load(root,"dev")
    old=load(root,"olddev")
    _,base=score.measure(score.base,old)
    frames=projectors(root)
    start=time.time()
    rows=[]
    best={}
    for lr in RATES:
        for method in METHODS:
            active=frames[method]
            pair=copy_pair(score.base)
            m,v=[[{k:np.zeros_like(w[k]) for k in MATRICES} for w in pair] for _ in range(2)]
            loss=[]
            for step in range(1,37):
                j=(step-1)*16
                batch=idx[:,j:j+16].copy()
                batch[0]-=j
                objective,grad=score.train(train[j:j+16],batch,pair)
                assert np.isfinite(objective)
                loss.append(objective)
                for layer,w in enumerate(pair):
                    proj=active[layer]
                    for k in MATRICES:
                        d=adam_step(grad[layer][k],m[layer][k],v[layer][k],step,lr)
                        w[k]+=proj(k,d) if proj else d
                del grad
                if method=="r10" and step%10==0:
                    active=refresh(pair,METHODS[method])
                if step%6==0:
                    new=score.measure(pair,dev)[0]
                    prior=score.old(pair,old,base)
                    row=dict(method=method,lr=lr,step=step,new_acc=new["acc"],new_loss=new["loss"],
                             old_kl=prior["kl"],old_loss=prior["loss"],batch_loss=loss[-6:],
                             new_hits=new["hits"],new_nll=new["nll"],old_kl_tokens=prior["token_kl"])
                    rows.append(row)
                    for suffix,target in TARGETS.items():
                        name=method+suffix
                        if name not in best or key(row,target)<key(best[name],target):
                            best[name]=row
                            bestfile=root/(name+".npz")
                            np.savez(bestfile,**{str(i)+k:w[k] for i,w in enumerate(pair) for k in MATRICES})
                    if step==36:
                        np.savez(root/f"{method}-{lr}.npz",**{str(i)+k:w[k] for i,w in enumerate(pair) for k in MATRICES})
                    print(round(time.time()-start,1),lr,method,step,"dev",new["acc"],
                          "NLL",round(new["loss"],3),"old KL",round(prior["kl"],4),flush=True)
            save(out/"validation.json",rows)
    save(out/"selected.json",best)


def test(root,out,score):
    # This phase cannot change any rate or checkpoint choice.
    best=json.loads((out/"selected.json").read_text())
    test=load(root,"test")
    old=load(root,"prose")
    facts=load(root,"facts")
    _,ref=score.measure(score.base,old)
    def metrics(pair):
        return {"new":score.measure(pair,test)[0],"old":score.old(pair,old,ref),
                "facts":score.measure(pair,facts)[0]}
    report={"base":metrics(score.base)}
    for method in METHODS:
        for chosen in [method+s for s in TARGETS]+[f"{method}-{lr}" for lr in RATES]:
            pair=copy_pair(score.base)
            with np.load(root/(chosen+".npz")) as f:
                for i,w in enumerate(pair):
                    for k in MATRICES:
                        w[k]=f[str(i)+k]
            report[chosen]=metrics(pair)
            row=report[chosen]
            print(chosen, row["new"]["acc"],row["old"]["kl"],sum(row["facts"]["hits"]),flush=True)
            if chosen in best:
                assert score.measure(pair,load(root,"dev"))[0]["hits"]==best[chosen]["new_hits"]
    save(out/"test.json",report)


if __name__=="__main__":
    root=Path(sys.argv[1])
    out=Path(sys.argv[2])
    out.mkdir(parents=True,exist_ok=True)
    if "--repeat" in sys.argv:
        RATES=EXTENDED
        TARGETS["-strict"]=1.
    if "--r10" in sys.argv:
        assert "--repeat" not in sys.argv
        METHODS={"r10":.99}
    args=[s for s in sys.argv[3:] if s not in ("--repeat","--r10")]
    score=Score(Weights(Path(args[0]) if args else MODEL))
    fit(root,out,score)
    test(root,out,score)
