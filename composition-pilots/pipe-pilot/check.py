"""Factor the old pairwise adapter. Swap one implementation without refitting partners."""
import sys
from pathlib import Path
OUT=Path(__file__).resolve().parent
sys.path.insert(0,str(OUT.parent/'fork-pilot'))
from machine import np,load,SEEDS,BITS,ROOT
from fit import model
from evaluate import params,decode
import csv
data=load()
picks=data['anchors'][:64]
pairs=np.triu_indices(8,k=1)
def bias(x):
    return np.column_stack((x,np.ones(len(x))))
def lift(x):
    return bias(np.column_stack((x,x[:,pairs[0]]*x[:,pairs[1]])))
def inv(x):
    return np.linalg.pinv(x.astype('d'),rcond=1e-6)
class Endpoint:
    def __init__(self,z):
        self.z=z
        self.refs=z[picks].astype('d')
        self.send=inv(bias(self.refs))
        self.bits=self.send@BITS[picks]
        self.receive=inv(lift(BITS[picks]))@self.refs
    def export(self,x,protocol):
        if protocol=='anchors':return bias(x)@self.send
        if protocol=='soft':return bias(x)@self.bits
        if protocol=='typed':return 2*(bias(x)@self.bits>=0).astype('d')-1
        if protocol=='id':return decode(x,self.z)
    def ingest(self,msg,protocol):
        if protocol=='anchors':return (msg@self.refs).astype('f')
        if protocol in ('typed','soft'):return (lift(msg)@self.receive).astype('f')
        if protocol=='id':return self.z[msg]

def run(ports,nets,protocol,data=data):
    order=data['orders']
    out=np.zeros_like(order)
    h=np.empty((len(order),16),'f')
    prev=None
    for j,kinds in enumerate(order.T):
        nxt=np.empty_like(h)
        for k in range(3):
            ix=np.where(kinds==k)[0]
            if j==0:
                x=ports[k].z[data['states'][ix,0]]
            else:
                x=h[ix].copy()
                for old in range(3):
                    if old==k:continue
                    sel=np.flatnonzero(prev[ix]==old)
                    msg=ports[old].export(x[sel],protocol)
                    x[sel]=ports[k].ingest(msg,protocol)
            u=ports[k].z[data['controls'][ix,j]]
            nxt[ix]=model(nets[k],np.hstack((x,u)))
            out[ix,j]=decode(nxt[ix],ports[k].z)
        h=nxt
        prev=kinds
    return out

def main():
    old=np.load(ROOT/'predictions.npz')
    weights=[load(f'weights-{s}.npz') for s in SEEDS]
    interfaces={(i,key):Endpoint(w['code_'+key]) for i,w in enumerate(weights) for key in ('shared','bits','sensor')}
    truth=data['states'][:,1:]
    rec=[]
    for b in ('shared','sensor','bits'):
        for protocol in ('anchors','typed','id'):
            preds=[]
            for i in range(5):
                parts=[((i+j)%5,key) for j,key in enumerate(['shared',b,'shared'])]
                ports=[interfaces[u] for u in parts]
                nets=[params(weights[m],key+str(k)) for k,(m,key) in enumerate(parts)]
                out=run(ports,nets,protocol)
                preds.append(out)
                rec.append(dict(middle=b,protocol=protocol,seed=SEEDS[i],
                           **{f'step{j}':int((out[:,j-1]==truth[:,j-1]).sum()) for j in (1,3,6,12)},
                           n=len(out)))
            answers=np.stack(preds)
            print(b,protocol,[(j,int((answers[:,:,j-1]==truth[:,j-1]).sum())) for j in (1,3,6,12)])
            if b=='shared' and protocol in ['anchors','id']:
                ref=old['map64' if protocol=='anchors' else 'snap_independent']
                print('Compared with prior run, differing predictions',int((answers!=ref).sum()),'of',answers.size)
    with (OUT/'scores.csv').open('w',newline='') as f:
        w=csv.DictWriter(f,fieldnames=list(rec[0]))
        w.writeheader()
        w.writerows(rec)
if __name__=='__main__':main()
