"""Generate fixed bindings, photo choices and balanced questions, then run the frozen LLM."""
from lm import *
from collections import defaultdict
import hashlib, zipfile
FEATURES=Path(os.environ.get('PHOTO_FEATURES',ROOT.parents[1]/'software/clean-clone-ii/artifacts/lm-math-vision-20261124/data'))
LABELS='airplane bird car cat deer dog horse monkey ship truck'.split()
NAMES=('John Jack Mike Adam Tom Mark Ben Sam Jane Mary Anne Lisa Rose Sue Max Joe Jill Peter Paul Dan Bill Anna Emma James'.split(),
       'Jeff Pat Sara Lee Kate Lucy George Ivy Amy Alex Steve Frank Matt Ray Alan June Harry Carl Gary Jim Joy David Chris Tim'.split())
# For each pattern, the two names are in order of occurrence. Label 0 means sender first.
BASE=[
 ('Today @ gave the ITEM to @.',0),('Today @ received the ITEM from @.',1),
 ('The ITEM was sent by @ to @.',0),('The ITEM was sent to @ by @.',1),
 ('Today @ passed the ITEM to @.',0),('Today @ got the ITEM from @.',1),
 ('The sender was @ and the receiver was @.',0),('The receiver was @ and the sender was @.',1)]
NOVEL=[
 ('From @, the ITEM went to @.',0),('To @, the ITEM came from @.',1),
 ('After @ handed it over, @ had the ITEM.',0),('After @ took it, @ no longer had the ITEM.',1),
 ('It was @ who delivered the ITEM to @.',0),('It was @ who accepted the ITEM from @.',1)]
ASK=(('Who was the sender?','Who was the receiver?'),('Who gave it away?','Who got it?'))
ITEMS=('book map gift letter key ball bag ticket'.split(),'parcel package envelope notebook'.split())
SEED=26015
def save(name,d):
    (ROOT/name).write_text(json.dumps(d,indent=2)+'\n')
def get(name):return json.loads((ROOT/name).read_text())
def readvision(trained=True):
    name='dino_'+('trained' if trained else 'untrained')+'_feats'
    with zipfile.ZipFile(FEATURES/(name+'.pt')) as z:
        def tensor(i,dtype):
            return np.frombuffer(z.read(name+'/data/'+str(i)),dtype=dtype)
        tr=tensor(0,'<f2').reshape(5000,6,384)[:,-1].astype('f')
        te=tensor(2,'<f2').reshape(8000,6,384)[:,-1].astype('f')
        a=tensor(1,'<i8');b=tensor(3,'<i8')
    assert np.all(np.bincount(a)==500) and np.all(np.bincount(b)==800)
    mu=tr.mean(0)
    def keys(x):
        x=x-mu
        return x/np.linalg.norm(x,axis=1,keepdims=True)
    return [(keys(tr),a),(keys(te),b)]
def make(y,test):
    rng=np.random.default_rng(SEED+test)
    pools=[list(rng.permutation(np.flatnonzero(y==c))) for c in range(10)]
    n=600 if test else 256
    # Uniform category frequency. Two groups per 10 boards consume each class equally.
    classes=[]
    for k in range(0,n,10):
        order=rng.permutation(10)
        groups=[rng.permutation(order[(i+np.arange(4))%10]).tolist() for i in range(10)]
        rng.shuffle(groups)
        classes+=groups
    base=rng.permutation(np.arange(n)%len(BASE))
    novel=rng.permutation(np.arange(n)%len(NOVEL))
    out=[]
    for i,c in enumerate(classes[:n]):
        source=[int(pools[k].pop()) for k in c]
        gallery=[int(pools[k].pop()) for k in c]
        perm=rng.permutation(4)
        aliases=rng.choice(NAMES[test],4,replace=False).tolist()
        pair=rng.choice(4,2,replace=False).tolist()
        board=dict(id=i,source=source,gallery=[gallery[k] for k in perm],aliases=aliases,pair=pair,
                   correct=np.argsort(perm)[pair].tolist(),prompts=[])
        for fresh in range(test+1):
            idx=int((novel if fresh else base)[i])
            form,sender=(NOVEL if fresh else BASE)[idx]
            sentence=form.replace('ITEM',str(rng.choice(ITEMS[fresh])))
            a,b,d=sentence.split('@')
            sentence=a+aliases[pair[0]]+b+aliases[pair[1]]+d
            for j,question in enumerate(ASK[fresh]):
                board['prompts'].append(dict(pattern=idx,question=sentence+' '+question+' Answer:',mention=int(sender^j)))
        out.append(board)
    chosen=[a for x in out for a in x['source']+x['gallery']]
    assert len(set(chosen))==8*n
    return out

def encode(m,boards,keys,mode,rng_seed=47):
    # Use the same projection matrix and the same name distribution in both splits.
    e=m.E[[m.vocab['Ġ'+name] for name in NAMES[0]]]
    mu=e.mean(0)
    radius=np.linalg.norm(e-mu,axis=-1).mean()
    if mode=='photo':
        W=projection_matrix(rng_seed)
        assert np.max(abs(W@W.T-np.eye(len(W))))<2e-5
        photo=mu+radius*(keys@W)
        assert np.max(np.abs(photo))<4
    grouped=defaultdict(list)
    for b in boards:
        for j,p in enumerate(b['prompts']):
            ids=m.ids(p['question'])
            loc=[ids.index(m.vocab['Ġ'+b['aliases'][u]]) for u in b['pair']]
            assert loc[0]<loc[1] and all(ids.count(ids[k])==1 for k in loc)
            grouped[len(ids)].append((b['id'],j,ids,loc,[b['source'][v] for v in b['pair']]))
    x=np.zeros((len(boards),len(boards[0]['prompts']),270),dtype='f')
    zero=np.zeros(x.shape[:2],dtype='f')
    for length,group in grouped.items():
        for ix in range(0,len(group),48):
            bi,pj,ids,loc,images=map(np.array,zip(*group[ix:ix+48]))
            h=m.E[ids].copy()
            at=(np.arange(len(h))[:,None],loc)
            if mode=='photo':h[at]=photo[images]
            if mode=='blank':h[at]=m.E[m.vocab['Ġperson']]
            candidates=h[at].copy()
            y,a=m.forward(h,loc)
            x[bi,pj]=a[:,:,0]-a[:,:,1]
            zero[bi,pj]=((candidates[:,0]-candidates[:,1])*y).sum(-1)
    assert np.isfinite(x).all() and np.isfinite(zero).all()
    return x,zero
def build():
    m=Model()
    vis=readvision()
    assert len(set(NAMES[0]+NAMES[1]))==48
    assert all(len(m.ids(' '+word))==1 for row in NAMES for word in row)
    meta={'seed':SEED,'lm_revision':m.revision,'projection_seed':47,'runtime':{},'numpy':np.__version__}
    for name in ('dino_trained_feats.pt','dino_untrained_feats.pt'):
        meta[name]=hashlib.sha256((FEATURES/name).read_bytes()).hexdigest()
    for test,(keys,y) in enumerate(vis):
        boards=make(y,test)
        split=('train','test')[test]
        save(split+'.json',boards)
        for mode in (['name','photo','blank'] if test else ['name','photo']):
            t=time.perf_counter()
            x,z=encode(m,boards,keys,mode)
            np.savez(ROOT/(split+'-'+mode+'.npz'),features=x,raw=z)
            meta['runtime'][split+'-'+mode]=round(time.perf_counter()-t,3)
            save('run.json',meta)
            print(split,mode,x.shape,meta['runtime'][split+'-'+mode],flush=True)
if __name__=='__main__':build()
