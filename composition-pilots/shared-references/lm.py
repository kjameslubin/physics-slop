"""Minimal batched inference for the local frozen SmolLM2 model. NumPy only."""
import os
for env in ('VECLIB_MAXIMUM_THREADS','OPENBLAS_NUM_THREADS','MKL_NUM_THREADS','OMP_NUM_THREADS'):
    os.environ[env]='2'
from pathlib import Path
import numpy as np
import json, time, re
ROOT=Path(__file__).resolve().parent
CACHE=Path(os.environ.get('HF_HUB_CACHE',Path.home()/'.cache/huggingface/hub'))
def projection_matrix(seed):
    return np.load(ROOT/f'projection-{seed}.npy')
def locate():
    return next(x.parent for x in (CACHE/'models--HuggingFaceTB--SmolLM2-135M-Instruct'/'snapshots').glob('*/model.safetensors') if x.is_file())
def weights(path):
    with path.open('rb') as f:
        n=int.from_bytes(f.read(8),'little')
        index=json.loads(f.read(n))
        values={}
        for k,spec in index.items():
            if k=='__metadata__':continue
            a,b=spec['data_offsets']
            assert spec['dtype']=='BF16'
            f.seek(8+n+a)
            v=np.frombuffer(f.read(b-a),dtype='<u2').astype('<u4')
            v<<=16
            values[k]=v.view('<f4').reshape(spec['shape'])
        return values

def norm(x,w):
    return (x/np.sqrt((x*x).mean(-1,keepdims=True)+1e-5))*w

class Model:
    def __init__(self):
        path=locate()
        self.revision=path.name
        self.vocab=json.loads((path/'vocab.json').read_text())
        self.inv={v:k for k,v in self.vocab.items()}
        self.ranks={tuple(s.split()):i for i,s in enumerate((path/'merges.txt').read_text().splitlines()) if not s.startswith('#version')}
        self.w=weights(path/'model.safetensors')
        assert all(np.isfinite(x).all() and abs(x).max()<200 for x in self.w.values())
        self.E=self.w['model.embed_tokens.weight']
        assert self.E.shape==(49152,576)
        self.layers=[]
        for i in range(30):
            def get(k):return self.w.pop('model.layers.'+str(i)+'.'+k+'.weight')
            qkv=np.concatenate([get('self_attn.'+k+'_proj') for k in 'qkv']).T
            gu=np.concatenate([get('mlp.'+k+'_proj') for k in ('gate','up')]).T
            self.layers.append((get('input_layernorm'),qkv,get('self_attn.o_proj').T,get('post_attention_layernorm'),gu,get('mlp.down_proj').T))
    def ids(self,text):
        # The prompts are ASCII words separated by spaces, with simple punctuation.
        tokens=[]
        for part in re.findall(r' ?[A-Za-z]+| ?[^ A-Za-z]+| +',text):
            seq=list(part.replace(' ','Ġ'))
            while len(seq)>1:
                pair=min(zip(seq,seq[1:]),key=lambda z:self.ranks.get(z,10**8))
                if pair not in self.ranks:break
                i=0
                nxt=[]
                while i<len(seq):
                    if tuple(seq[i:i+2])==pair:
                        nxt.append(seq[i]+seq[i+1]);i+=2
                    else:nxt.append(seq[i]);i+=1
                seq=nxt
            tokens.extend(self.vocab[x] for x in seq)
        assert ''.join(self.inv[t] for t in tokens).replace('Ġ',' ')==text
        return tokens
    def forward(self,h,loc,capture=None,positions=None):
        B,T,_=h.shape
        freq=np.outer(np.arange(T),100000.**(-np.arange(32)/32)).astype('f')
        cs=np.cos(freq);sn=np.sin(freq)
        def rotary(x):
            a,b=np.split(x,2,axis=-1)
            return np.concatenate((a*cs-b*sn,b*cs+a*sn),axis=-1)
        mask=np.triu(np.full((T,T),-np.inf,'f'),k=1)
        heads=[]
        h=h.reshape(B*T,576)
        for ln,qkv,out,ln2,gu,down in self.layers:
            v=norm(h,ln)@qkv
            assert np.isfinite(v).all(),("qkv",len(heads))
            q,k,v=np.split(v.reshape(B,T,15,64).transpose(0,2,1,3),[9,12],axis=1)
            q=rotary(q).reshape(B,3,3,T,64)
            k=rotary(k)[:,:,None,:,:]
            att=(q@k.swapaxes(-1,-2))*.125+mask
            att-=att.max(-1,keepdims=True)
            np.exp(att,out=att)
            assert np.isfinite(att).all() and att.max()<=1,("attention",len(heads))
            att/=att.sum(-1,keepdims=True)
            last=att[:,:,:,-1,:].reshape(B,9,T)
            heads.append(np.take_along_axis(last,loc[:,None,:],axis=2))
            joined=(att@v[:,:,None,:,:]).transpose(0,3,1,2,4).reshape(B*T,576)
            h+=joined@out
            assert np.isfinite(h).all(),("post-attention",len(heads))
            gg=norm(h,ln2)@gu
            assert np.isfinite(gg).all(),("gate-up",len(heads))
            gate,up=np.split(gg,2,axis=-1)
            with np.errstate(over='ignore'):
                hid=(gate/(1+np.exp(-gate)))*up
                assert np.isfinite(hid).all(),("silu",len(heads))
                assert abs(hid).max()<1e6,('huge',abs(gg).max(),abs(hid).max(),len(heads))
                y=hid@down
                if not np.isfinite(y).all() or abs(y).max()>1e7:
                    raise ValueError(('down',len(heads),abs(hid).max(),abs(down).max(),abs(y).max(),abs(hid@down).max()))
                h+=y
            if positions is not None and len(heads) in (6,15,24,30):
                positions.append(h.reshape(B,T,-1)[np.arange(B)[:,None],loc].copy())
            if capture is not None and len(heads) in (6,15,24):
                z=h.reshape(B,T,-1)
                for vout in [z.mean(1),z[:,-1]]:
                    capture.append(vout/np.maximum(np.linalg.norm(vout,axis=-1,keepdims=True),1e-10))
            if not np.isfinite(h).all() or np.max(np.abs(h))>1e7: raise ValueError((B,T,np.nanmax(np.abs(h)),len(heads)))
        return norm(h.reshape(B,T,576)[:,-1,:],self.w['model.norm.weight']),np.concatenate(heads,axis=1)

if __name__=='__main__':
    m=Model()
    prompt='The capital of France is'
    v=m.ids(prompt)
    print(v, [m.inv[t] for t in v],sum(p.size for layer in m.layers for p in layer)+m.E.size+576,flush=True)
    for batch in [1,16]:
        x=np.tile(m.E[v],(batch,3,1)).reshape(batch,-1,576)
        x[:,-len(v):]=m.E[v]
        if batch==1:x=x[:,:len(v)].copy()
        t=time.perf_counter()
        y,_=m.forward(x,np.tile([0,1],(batch,1)))
        print(batch,time.perf_counter()-t,[m.inv[i] for i in (y[0]@m.E.T).argsort()[-5:][::-1]],flush=True)
