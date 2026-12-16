"""Prepare frozen Qwen3 features, never writing to the model cache."""
from pathlib import Path
import hashlib
import sys
import numpy as np
sys.path.insert(0,str(Path(__file__).resolve().parent.parent))
from qwen import MODEL, Weights, Tokenizer, positions, forward, MATRICES
from orders import orders, DEV_TEXT


def batch(t,rows):
    sentences=[]
    index=[]
    for i,(question,answer) in enumerate(rows):
        x=t.encode(question,add_special_tokens=False).ids
        y=t.encode(question+answer,add_special_tokens=False).ids
        assert len(y)==len(x)+1 and y[:-1]==x
        sentences.append(x)
        index.append((i,len(x)-1,y[-1]))
    return pad(sentences),np.array(index).T


def pad(seq):
    a=np.zeros((len(seq),max(map(len,seq))),dtype=int)
    for i,row in enumerate(seq):
        a[i,:len(row)]=row
    return a


def prose(t):
    seq=[t.encode(s,add_special_tokens=False).ids for s in DEV_TEXT]
    idx=[(i,j-1,row[j]) for i,row in enumerate(seq) for j in range(1,len(row))]
    return pad([s[:-1] for s in seq]),np.asarray(idx).T


def main(root,model,repeat=False):
    root.mkdir(exist_ok=True,parents=True)
    t=Tokenizer.from_file(str(model/"tokenizer.json"))
    store=Weights(model)
    with store.file.open("rb") as f:
        assert hashlib.file_digest(f,"sha256").hexdigest()=="f47f71177f32bcd101b7573ec9171e6a57f4f4d31148d38e382306f42996874b"
    groups={k:batch(t,v) for k,v in orders(repeat).items()}
    groups["olddev"]=prose(t)
    groups.update({k:positions(t,k) for k in ("prose","facts")})
    for key,(ids,idx) in groups.items():
        print(key,ids.shape,idx.shape)
    emb=store.get("model.embed_tokens")
    h={k:emb[x] for k,(x,idx) in groups.items()}
    del emb
    for i in range(26):
        w=store.block(i)
        for k,x in h.items():
            for j in range(0,len(x),96):
                x[j:j+96]=forward(x[j:j+96],w)
        if i%5==0: print("Layer",i,flush=True)
    for k,x in h.items():
        np.savez(root/(k+".npz"),x=x,idx=groups[k][1])
    for i in (26,27):
        w=store.block(i)
        data={}
        for key in MATRICES:
            u,s,vh=np.linalg.svd(w[key],full_matrices=False)
            assert np.linalg.norm((u*s)@vh-w[key])<1e-5*np.linalg.norm(w[key])
            data[key+"u"]=u
            data[key+"v"]=np.ascontiguousarray(vh.T)
        np.savez(root/f"basis{i}.npz",**data)
        print("SVD",i,flush=True)


if __name__=="__main__":
    args=[s for s in sys.argv[1:] if s!="--repeat"]
    main(Path(args[0]),Path(args[1]) if len(args)>1 else MODEL,"--repeat" in sys.argv)
