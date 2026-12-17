"""Read the fixed local photo archive and reproduce DINOv2-small CLS inference in fp32."""
from cases import *
from PIL import Image,ImageEnhance,ImageOps
import ctypes,ctypes.util,io

def pictures(split='test'):
    p=next((CACHE/'datasets--tanganke--stl10'/'snapshots').glob('*/data/'+split+'-*.parquet'))
    try:
        import pyarrow.parquet as pq
        return [z['bytes'] for z in pq.read_table(p,columns=['image'])['image'].to_pylist()]
    except ImportError:pass
    # Only the dictionary pages of this fixed snapshot: 80 independent groups of
    # 100 distinct PNG values. Check row order against cached DINO outputs.
    sn=ctypes.CDLL(ctypes.util.find_library('snappy') or 'libsnappy.dylib')
    sn.snappy_uncompress.argtypes=[ctypes.c_char_p,ctypes.c_size_t,ctypes.c_char_p,ctypes.POINTER(ctypes.c_size_t)]
    blob=p.read_bytes()
    def num(start):
        z=0
        for j in range(5):
            b=blob[start+j]
            z|=(b&127)<<(7*j)
            if b<128: return z>>1
        raise ValueError()
    values=[]
    for match in re.finditer(b'\x15\x04\x15([\x80-\xff]{2,4}.)\x15([\x80-\xff]{2,4}.)\x4c\x15\xc8\x01\x15\x00\x12\x00\x00',blob,re.S):
        n=num(match.start(1));m=num(match.start(2))
        assert 100000<n<4000000 and 100000<m<4000000
        buf=ctypes.create_string_buffer(n)
        size=ctypes.c_size_t(n)
        a=match.end()
        assert sn.snappy_uncompress(blob[a:a+m],m,buf,ctypes.byref(size))==0 and size.value==n
        block=buf.raw
        i=0
        for _ in range(100):
            l=int.from_bytes(block[i:i+4],'little')
            i+=4
            v=block[i:i+l]
            i+=l
            assert v[:4]==b'\x89PNG' and v[-8:]==b'IEND\xaeB`\x82'
            values.append(v)
        assert i==n
    assert len(values)==(8000 if split=='test' else 5000)
    return values
def picture(raw):return Image.open(io.BytesIO(raw)).convert('RGB')
def change(im):
    im=ImageOps.mirror(im.crop((7,6,91,90))).resize((96,96),Image.Resampling.BICUBIC)
    im=ImageEnhance.Brightness(im).enhance(.82)
    im.paste((128,128,128),(50,36,72,58))
    return im

def cubic_matrix(n,m):
    # Bicubic interpolation with half-pixel centers and replicated edges.
    x=(np.arange(m)+.5)*n/m-.5
    y=np.arange(-2,n+2)
    a=np.abs(x[:,None]-y[None,:])
    mat=np.where(a<=1,1.25*a**3-2.25*a**2+1,np.where(a<2,-.75*a**3+3.75*a**2-6*a+3,0))
    w=np.zeros((m,n))
    for j,k in enumerate(y):w[:,np.clip(k,0,n-1)]+=mat[:,j]
    assert np.max(abs(w.sum(1)-1))<1e-5
    return w.astype('f')

def ln(x,wt,k):
    h=x-x.mean(-1,keepdims=True)
    return h/np.sqrt((h*h).mean(-1,keepdims=True)+1e-6)*wt[k+'.weight']+wt[k+'.bias']
def lin(x,wt,k):return x@wt[k+'.weight'].T+wt[k+'.bias']
def gelu(x):
    # Abramowitz and Stegun approximation of erf for the exact GELU.
    a=np.abs(x)*.7071067811865476
    t=1/(1+.3275911*a)
    p=(((((1.061405429*t-1.453152027)*t)+1.421413741)*t-.284496736)*t+.254829592)*t
    return .5*x*(1+np.sign(x)*(1-p*np.exp(-a*a)))
class Vision:
    def __init__(self):
        path=next((CACHE/'models--facebook--dinov2-small'/'snapshots').glob('*/model.safetensors'))
        self.revision=path.parent.name
        with path.open('rb') as f:
            n=int.from_bytes(f.read(8),'little')
            spec=json.loads(f.read(n))
            w={}
            for key,info in spec.items():
                if key=='__metadata__':continue
                assert info['dtype']=='F32'
                a,b=info['data_offsets']
                f.seek(n+8+a)
                w[key]=np.frombuffer(f.read(b-a),'<f4').reshape(info['shape'])
        self.w=w
        p=w['embeddings.position_embeddings']
        mat=cubic_matrix(37,16)
        embed=np.einsum('ij,jkc,lk->ilc',mat,p[0,1:].reshape(37,37,384),mat,optimize=True)
        self.pos=np.concatenate((p[0,:1],embed.reshape(256,384)))
    def encode(self,images):
        b=len(images)
        rgb=np.stack([np.asarray(im.resize((256,256),Image.Resampling.BICUBIC).crop((16,16,240,240))) for im in images])
        x=(rgb.astype('f')/255-np.array([.485,.456,.406],'f'))/np.array([.229,.224,.225],'f')
        patches=x.reshape(b,16,14,16,14,3).transpose(0,1,3,5,2,4).reshape(-1,588)
        w=self.w
        h=patches@w['embeddings.patch_embeddings.projection.weight'].reshape(384,-1).T+w['embeddings.patch_embeddings.projection.bias']
        tok=np.broadcast_to(w['embeddings.cls_token'],(b,1,384))
        h=(np.concatenate((tok,h.reshape(b,256,384)),axis=1)+self.pos).reshape(-1,384)
        for l in range(12):
            k=f'encoder.layer.{l}.'
            z=ln(h,w,k+'norm1')
            q,a,v=[lin(z,w,k+'attention.attention.'+j).reshape(b,257,6,64).transpose(0,2,1,3) for j in ('query','key','value')]
            att=(q@a.swapaxes(-1,-2))*.125
            att-=att.max(-1,keepdims=True)
            np.exp(att,out=att)
            att/=att.sum(-1,keepdims=True)
            z=(att@v).transpose(0,2,1,3).reshape(-1,384)
            h+=lin(z,w,k+'attention.output.dense')*w[k+'layer_scale1.lambda1']
            z=gelu(lin(ln(h,w,k+'norm2'),w,k+'mlp.fc1'))
            h+=lin(z,w,k+'mlp.fc2')*w[k+'layer_scale2.lambda1']
        assert np.isfinite(h).all()
        return h.reshape(b,257,384)[:,0].copy()
def cached():
    with zipfile.ZipFile(FEATURES/'dino_trained_feats.pt') as z:
        tr=np.frombuffer(z.read('dino_trained_feats/data/0'),'<f2').reshape(5000,6,384)[:,-1].astype('f')
        te=np.frombuffer(z.read('dino_trained_feats/data/2'),'<f2').reshape(8000,6,384)[:,-1].astype('f')
    return tr.mean(0),te
def unit(x):return x/np.linalg.norm(x,axis=-1,keepdims=True)
if __name__=='__main__':
    images=pictures()
    print('photos',len(images))
    m=Vision()
    ids=np.arange(0,8000,1000)
    t=time.perf_counter()
    h=m.encode([picture(images[i]) for i in ids])
    mean,v=cached()
    print('seconds',time.perf_counter()-t,'cosine',(unit(h-mean)*unit(v[ids]-mean)).sum(-1))
