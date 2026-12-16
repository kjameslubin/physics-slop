"""CPU implementation of Qwen3-0.6B for a last-block experiment."""
from pathlib import Path
import argparse
import json
import struct
import hashlib
import numpy as np
from tokenizers import Tokenizer
from examples import TRAIN, PROSE, FACTS, REPHRASED

REV = "c1899de289a04d12100db370d81485cdf75e47ca"
MODEL = Path.home()/".cache/huggingface/hub/models--Qwen--Qwen3-0.6B/snapshots"/REV
MATRICES = ("q", "k", "v", "o", "gate", "up", "down")
SETS = ("train", "facts", "prose", "rephrased")


class Weights:
    def __init__(self, root):
        config = json.loads((root/"config.json").read_text())
        assert (config["model_type"],config["num_hidden_layers"],config["hidden_size"],
                config["num_attention_heads"],config["num_key_value_heads"],
                config["head_dim"],config["rms_norm_eps"],config["rope_theta"]) == (
                    "qwen3",28,1024,16,8,128,1e-6,1e6)
        self.file = root/"model.safetensors"
        with self.file.open("rb") as f:
            n, = struct.unpack("<Q",f.read(8))
            self.index = json.loads(f.read(n))
        self.offset = n+8

    def get(self, name):
        row = self.index[name+".weight"]
        assert row["dtype"] == "BF16"
        x = np.memmap(self.file, mode="r", dtype="<u2",
                      offset=self.offset+row["data_offsets"][0],shape=tuple(row["shape"]))
        return (x.astype("<u4")<<16).view("<f4")

    def block(self, i):
        pre = f"model.layers.{i}."
        w = {key:self.get(pre+("self_attn." if key in ("q","k","v","o") else "mlp.")
                          +key+"_proj") for key in MATRICES}
        for name in ("input_layernorm","post_attention_layernorm","self_attn.q_norm","self_attn.k_norm"):
            w[name.split(".")[-1]]=self.get(pre+name)
        return w


def rms(x, w):
    return x*(1/np.sqrt((x*x).mean(-1, keepdims=True)+1e-6))*w


def rms_grad(dy, x, w):
    t = 1/np.sqrt((x*x).mean(-1, keepdims=True)+1e-6)
    d = dy*w
    return t*(d - x*(t*t)*(d*x).mean(-1, keepdims=True))


def rope(a, backward=False):
    # [batch, heads, time, width], half-split convention
    width = a.shape[-1]
    freq = 1e6**(-np.arange(0,width,2)/width)
    theta = np.outer(np.arange(a.shape[2]),freq)
    if backward:
        theta = -theta
    co,si = np.cos(theta).astype(a.dtype),np.sin(theta).astype(a.dtype)
    x,y=np.split(a,2,axis=-1)
    return np.concatenate((x*co-y*si,y*co+x*si),axis=-1)


def softmax(x):
    p = np.exp(x-x.max(-1,keepdims=True))
    return p/p.sum(-1,keepdims=True)


def forward(x,w,track=False,head=128,with_input_grad=False):
    b,t,d=x.shape
    n=b*t
    def heads(a):
        return a.reshape(b,t,-1,head).transpose(0,2,1,3)
    def flat(a):
        return a.transpose(0,2,1,3).reshape(n,-1)
    def expand(a):
        return np.repeat(a,2,axis=1)
    def collapse(a):
        return a.reshape(b,-1,2,t,head).sum(2)
    x=x.reshape(n,d)
    a=rms(x,w["input_layernorm"])
    q0,k0,v=[heads(a@w[i].T) for i in ("q","k","v")]
    q=rope(rms(q0,w["q_norm"]))
    k=expand(rope(rms(k0,w["k_norm"])))
    ve=expand(v)
    scores=(q@k.swapaxes(-1,-2))*(head**-0.5)
    future=np.triu_indices(t,1)
    scores[:,:,future[0],future[1]]=-np.inf
    p=softmax(scores)
    att=flat(p@ve)
    h=x+att@w["o"].T
    z=rms(h,w["post_attention_layernorm"])
    gate=z@w["gate"].T
    up=z@w["up"].T
    sigmoid=1/(1+np.exp(np.clip(-gate,-80,80)))
    mid=gate*sigmoid*up
    out=(h+mid@w["down"].T).reshape(b,t,d)
    if not track:
        return out

    def backward(dout):
        # The one-block experiment stops at the frozen layer boundary.
        g={}
        dy=dout.reshape(n,d)
        g["down"]=dy.T@mid
        dm=dy@w["down"]
        dgate=dm*up*sigmoid*(1+gate*(1-sigmoid))
        dup=dm*gate*sigmoid
        g["gate"]=dgate.T@z
        g["up"]=dup.T@z
        dz=dgate@w["gate"]+dup@w["up"]
        dh=dy+rms_grad(dz,h,w["post_attention_layernorm"])
        g["o"]=dh.T@att
        da=heads(dh@w["o"])
        dv=collapse(p.swapaxes(-1,-2)@da)
        dp=da@ve.swapaxes(-1,-2)
        dl=p*(dp-(p*dp).sum(-1,keepdims=True))*(head**-0.5)
        dq=rope(dl@k,True)
        dk=rope(collapse(dl.swapaxes(-1,-2)@q),True)
        dq0=flat(rms_grad(dq,q0,w["q_norm"]))
        dk0=flat(rms_grad(dk,k0,w["k_norm"]))
        dv0=flat(dv)
        g["q"]=dq0.T@a
        g["k"]=dk0.T@a
        g["v"]=dv0.T@a
        if with_input_grad:
            da=dq0@w["q"]+dk0@w["k"]+dv0@w["v"]
            return g,(dh+rms_grad(da,x,w["input_layernorm"])).reshape(b,t,d)
        return g
    return out,backward


def positions(tokenizer, name):
    sentences=[]
    index=[]
    def ids(s):
        return tokenizer.encode(s,add_special_tokens=False).ids
    if name=="prose":
        for j,s in enumerate(PROSE):
            tokens=ids(s)
            sentences.append(tokens[:-1])
            index.extend((j,i-1,tokens[i]) for i in range(1,len(tokens)))
    else:
        rows=dict(train=TRAIN,facts=FACTS,rephrased=REPHRASED)[name]
        for j,(prompt,answer) in enumerate(rows):
            tokens=ids(prompt+answer)
            base=ids(prompt)
            begin=len(base)
            assert tokens[:begin]==base and len(tokens)>begin>0
            end=len(tokens) if name=="train" else begin+1
            sentences.append(tokens[:end-1])
            index.extend((j,i-1,tokens[i]) for i in range(begin,end))
    # Right padding is never visible to a scored token under causal attention.
    seq=np.zeros((len(sentences),max(map(len,sentences))),dtype=int)
    for j,row in enumerate(sentences):
        seq[j,:len(row)]=row
    return seq,np.asarray(index).T


def prepare(model,cache):
    cache.mkdir(parents=True,exist_ok=True)
    store=Weights(model)
    tok=Tokenizer.from_file(str(model/"tokenizer.json"))
    with store.file.open("rb") as f:
        sha=hashlib.file_digest(f,"sha256").hexdigest()
    print("Checkpoint SHA-256",sha,flush=True)
    assert sha=="f47f71177f32bcd101b7573ec9171e6a57f4f4d31148d38e382306f42996874b"
    data={k:positions(tok,k) for k in SETS}
    print("Input shapes and scored tokens",[(k,x.shape,len(i[0])) for k,(x,i) in data.items()])
    emb=store.get("model.embed_tokens")
    contexts={k:emb[x] for k,(x,i) in data.items()}
    del emb
    for i in range(27):
        w=store.block(i)
        for k in SETS:
            contexts[k]=forward(contexts[k],w)
        if i%5==1: print("Cached through layer",i,flush=True)
    arrays={k+x:v for k in SETS for x,v in (("_x",contexts[k]),("_idx",data[k][1]))}
    np.savez(cache/"contexts.npz",**arrays)
    w=store.block(27)
    arrays={}
    for key in MATRICES:
        u,s,vh=np.linalg.svd(w[key],full_matrices=False)
        assert np.linalg.norm((u*s)@vh-w[key])<1e-5*np.linalg.norm(w[key])
        arrays[key+"_u"]=u
        arrays[key+"_v"]=np.ascontiguousarray(vh.T)
        print("SVD",key,w[key].shape,"largest and smallest",s[0],s[-1],flush=True)
    np.savez(cache/"bases.npz",**arrays)


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("cache",type=Path)
    parser.add_argument("--model",type=Path,default=MODEL)
    args=parser.parse_args()
    prepare(args.model,args.cache)
