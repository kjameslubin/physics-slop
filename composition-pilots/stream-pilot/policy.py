"""Online token mining, synthetic trace replay and a learned beam policy."""
from engine import np,model,train,Counter

MAXACT=22
WIDTH=128
STOP=250000

def orient(p):
    return tuple(t^(p[0]&1) for t in p)

def parse(p,alphabet):
    # Shortest complete parse, deterministic preference for an older action.
    best=[None]*(len(p)+1)
    best[-1]=()
    for i in range(len(p)-1,-1,-1):
        best[i]=min(((j,)+best[i+len(w)] for j,w in enumerate(alphabet)
                    if p[i:i+len(w)]==w),key=len)
    return best[0]

def flatten(path,alphabet):
    return tuple(a for t in path for a in alphabet[t])

class Policy:
    def __init__(self,eng,arm,seed):
        assert arm in ['fixed','random','guided']
        self.eng=eng
        self.arm=arm
        self.actions=[(i,) for i in range(6)]
        self.examples=[]
        self.rng=np.random.default_rng(83545+seed)
        self.net=None
        self.eye=np.eye(MAXACT+1,dtype='f')
        self.count=0
        self.seed=seed
        self.width=WIDTH
        self.limit=STOP

    def mine(self):
        if len(self.actions)>=MAXACT:
            return [],0
        existing=set(self.actions)
        # A program contributes at most once, including its swapped version.
        unique=sorted(set(orient(p) for p,_,_ in self.examples if p))
        support=Counter()
        lengths={}
        tried=0
        for p in unique:
            code=parse(p,self.actions)
            local=set()
            for width in (2,3):
                for i in range(len(code)-width+1):
                    body=orient(flatten(code[i:i+width],self.actions))
                    tried+=1
                    if len(body)<=7 and body not in existing:
                        local.add(body)
                        lengths[body]=width
            support.update(local)
        ranked=[]
        for body,n in support.items():
            k=lengths[body]
            saving=n*(k-1)-k
            if n>=3 and saving>0:
                ranked.append((-saving,-n,body))
        if not ranked:
            return [],tried
        neg,ns,body=min(ranked)
        token=len(self.actions)
        self.actions.extend([body,tuple(t^1 for t in body)])
        return dict(token=token,body=body,support=-ns,saved=-neg),tried

    def features(self,prev,h,y):
        # Pool alignment of both register embeddings with the desired output.
        f=(self.eng.code(h)*self.eng.code(y)).reshape(len(h),-1,16).mean(1)
        return np.hstack([self.eye[prev].reshape(len(h),-1),f])

    def sleep(self,bill):
        if not self.examples:
            return 0
        pairs=[]
        chosen=self.rng.choice(len(self.examples),min(32,len(self.examples)),replace=False)
        for idx in chosen:
            p,old,target=self.examples[idx]
            code=parse(p,self.actions)
            fresh=self.rng.integers(0,65536,(3,4),dtype=np.uint16)
            simulated=self.eng.run(p,fresh,bill)
            for items,goal in ((old,target),(fresh,simulated)):
                prev=np.array([[MAXACT,MAXACT]])
                h,u,v=items
                for a in code:
                    pairs.append((self.features(prev,h[None],goal)[0],a))
                    h=self.eng.run(self.actions[a],(h,u,v),bill)
                    prev[0]=[prev[0,1],a]
        if not pairs:
            return 0
        x=np.stack([q[0] for q in pairs])
        y=np.eye(MAXACT,dtype='f')[[q[1] for q in pairs]]
        batch=64
        ids=self.rng.choice(len(x),size=max(128,len(x)//batch*batch),replace=True)
        self.shape=(x.shape[1],32,MAXACT)
        self.net,log=train(self.shape,x[ids],y[ids],self.seed*1000+self.count,20,batch,.008)[20]
        self.forward=log['forward_macs']
        bill.macs+=log['training_macs']
        return len(pairs)

    def update(self,p,items,y,bill):
        self.count+=1
        if p is not None:
            self.examples.append((p,items[:,:4].copy(),y[:4].copy()))
        new=[]
        tried=0
        used=0
        if self.arm!='fixed' and self.count%4==0:
            new,tried=self.mine()
        if self.arm!='random' and self.count%8==0:
            used=self.sleep(bill)
        return dict(library=self.actions[6::2],promoted=new,mining_proposals=tried,
                    learning_rows=used)

    def beam(self,items,y,bill):
        x,u,v=items[:,:4]
        target=y[:4]
        h=x[None]
        prev=np.full((1,2),MAXACT,dtype='int32')
        paths=np.empty((1,0),np.int16)
        length=np.zeros(1,np.int16)
        score=np.zeros(1)
        actions=self.actions
        lens=np.array(list(map(len,actions)),np.int16)
        checked=set()
        for depth in range(1,14):
            n=len(h)
            valid=lens[:,None]+length[None,:]<=13
            if not valid.any():
                break
            if self.net is not None:
                features=self.features(prev,h,target)
                logits=5*model(self.net,features)[:,:len(actions)]
                bill.macs+=n*self.forward
                logits-=logits.max(1,keepdims=True)
                priorities=(logits-np.log(np.exp(logits).sum(1,keepdims=True))).T+score
            else:
                priorities=self.rng.random((len(actions),n))
            child=np.empty((len(actions),n,4),dtype=np.uint16)
            for a,body in enumerate(actions):
                ok=valid[a]
                if ok.any():
                    arg=h[ok]
                    child[a,ok]=self.eng.run(body,(arg,u,v),bill)
                    if a>=6:
                        bill.hit[a//2]+=arg.size
            bill.candidates+=int(valid.sum())
            matches=np.flatnonzero(valid&((child==target).sum(2)>=3))
            if len(matches):
                ix=matches[np.argsort(-priorities.ravel()[matches],kind='stable')]
                for flat in ix[:32]:
                    a,row=divmod(int(flat),n)
                    code=tuple(map(int,paths[row]))+(a,)
                    p=flatten(code,actions)
                    if p not in checked:
                        checked.add(p)
                        if self.eng.verify(p,items,y,bill):
                            return p,code
            if bill.steps>=self.limit or depth==13:
                break
            # Deduplicate on all four screening states. No labels from outside training.
            eligible=np.flatnonzero(valid&((lens[:,None]+length[None])<13))
            if not len(eligible):
                break
            ordered=eligible[np.argsort(-priorities.ravel()[eligible],kind='stable')]
            values=child.reshape(-1,4)[ordered].view('uint64').ravel()
            _,keep=np.unique(values,return_index=True)
            keep=ordered[np.sort(keep)[:self.width]]
            a,row=np.divmod(keep,n)
            h=child[a,row]
            length=length[row]+lens[a]
            prev=np.column_stack((prev[row,1],a))
            paths=np.column_stack((paths[row],a))
            score=priorities[a,row]
        return None,None
