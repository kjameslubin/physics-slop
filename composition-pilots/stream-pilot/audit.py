"""Fresh execution from stored weights, traces and task seeds. No search to select winners."""
import csv
from engine import np,json,BASE,DIR,SEEDS,Counter
from world import stream,examples
from nested import SHIFT
from compare import read
from score import write,fmt

def network(db,stem,X):
    for j in [0,2,4]:
        X=X.dot(db[stem+str(j)])+db[stem+str(j+1)]
        if j!=4:
            X[X<0]=0
    return X

def nearest(z,Y):
    return ((z*z).sum(1)-2*Y.dot(z.T)).argmin(1)

def byte_maps(seed,stats):
    db=dict(np.load(BASE/f'weights-{seed}.npz'))
    z=db['code_shared'].astype('float64')
    w=np.load(DIR/f'table-{seed}.npz')
    X=np.c_[np.tile(z,(256,1)),z.repeat(256,0)]
    for k in range(3):
        dec=np.concatenate([nearest(z,network(db,'shared'+str(k)+'_',a)) for a in np.split(X,64)])
        mismatch=int(np.sum(dec!=w['table'][k].ravel()))
        stats['byte_decisions']+=len(dec)
        stats['byte_changes_fp64']+=mismatch
    return z,w['table']

def replay(P,X,table=None):
    # Separate register arithmetic, with explicit bit operations for true answers.
    s,u,v=X.astype('int64')
    hi,lo=divmod(s,256)
    for tok in P:
        left,right=divmod((u,v)[tok%2],256)
        def rule(q,c):
            if table is not None:
                return table[tok//2,c,q].astype('int64')
            a=np.unpackbits(q.astype('uint8')[:,None],axis=1,bitorder='little')
            b=np.unpackbits(c.astype('uint8')[:,None],axis=1,bitorder='little')
            if tok<2:
                y=np.where(b[:,:1],a[:,[7,0,1,2,3,4,5,6]],a[:,[1,2,3,4,5,6,7,0]])
            elif tok<4:
                y=(a+b)%2
            else:
                y=np.where(np.repeat(b[:,::2],2,axis=1),a[:,[1,0,3,2,5,4,7,6]],a)
            return np.packbits(y,axis=1,bitorder='little')[:,0].astype('int64')
        a,b=rule(hi,left),rule(lo,right)
        hi,lo=(a//16)*16+b%16,(b//16)*16+a%16
    return hi*256+lo

def orient(p):
    return tuple(t^(p[0]%2) for t in p)

def check_arms(s,shift,arms,table,stats):
    stream_seed=s+shift
    tasks,small,big=stream(stream_seed)
    assert len(set(p for l,p in tasks))==116
    assert all(not any(orient(p[i:i+3]) in small for i in range(11)) for l,p in tasks if l=='unrelated')
    X=[examples(stream_seed,i,True) for i in range(116)]
    T=[replay(p,x) for (_,p),x in zip(tasks,X)]
    for i,x in enumerate(X):
        train=examples(stream_seed,i)
        assert np.unique(np.hstack([x,train]),axis=1).shape[1]==1088
    stats['unique_task_tests']+=116*1024
    for arm in arms:
        cold=arm=='cold'
        name='cold' if cold else 'choices-'+arm
        rec=json.loads((DIR/f'{name}-{s}.json').read_text())
        pred=np.load(DIR/f'pred-{arm}-{s}.npz')['y']
        rows=read('cold.csv' if cold else ('fresh-' if shift else '')+'scores.csv')
        rows=[r for r in rows if int(r['seed'])==s and r.get('arm',arm)==arm]
        assert len(rows)==len(rec)==len(pred)
        past=set()
        library=[]
        for ix,(r,saved,summary) in enumerate(zip(rec,pred,rows)):
            i=r['index']
            assert i==ix+(56 if cold else 0)==int(summary['i'])-1
            p=r['program']
            code=r.get('trace' if cold else 'beam_trace')
            if code is not None:
                rebuilt=[]
                for t in code:
                    if t<6:
                        rebuilt.append(t)
                    else:
                        rebuilt.extend(a^(t%2) for a in library[t//2-3])
                assert rebuilt==p
                stats['trace_expansions']+=1
            if p is not None:
                assert len(p)<=13
                train=examples(stream_seed,i)
                assert np.sum(replay(p,train,table)==replay(tasks[i][1],train))>=.95*64
                if p:
                    past.add(orient(p))
                got=replay(p,X[i],table)
            else:
                got=np.full(1024,-1)
            assert np.array_equal(got,saved),(s,arm,i)
            assert int((got==T[i]).sum())==int(summary['correct'])
            stats['prediction_entries']+=len(got)
            stats['tasks_checked']+=1
            library=r.get('library',[])
            if r.get('promoted'):
                body=tuple(r['promoted']['body'])
                support=sum(any(orient(q[j:j+len(body)])==body for j in range(len(q)-len(body)+1)) for q in past)
                assert support>=r['promoted']['support']>=3
                assert r['promoted']['saved']>0
                stats['promotions_checked']+=1

def check_students(s,z,table,stats):
    history=json.loads((DIR/f'choices-guided-{s}.json').read_text())
    for row in read('jit.csv'):
        if int(row['seed'])!=s:
            continue
        key=int(row['token'])//2
        n=int(row['task'])
        counts=[r['heat'].get(str(key),0) for r in history]
        assert sum(counts[:n])==int(row['uses'])
        if int(row['trigger']):
            assert sum(counts[:n-1])<int(row['threshold'])<=sum(counts[:n])
        assert sum(counts[n:])==int(row['future_calls'])
        inp=np.random.default_rng([18329,s,key]).integers(0,65536,(3,6144),dtype=np.uint16)[:,4096:]
        teacher=replay(tuple(map(int,row['body'].split())),inp,table)
        par=dict(np.load(DIR/f'student-{s}-{key}.npz'))
        X=np.hstack([np.c_[z[r//256],z[r%256]] for r in inp])
        out=network(par,'w',X)
        guess=nearest(z,out[:,:16])*256+nearest(z,out[:,16:])
        assert int(np.sum(guess==teacher))==int(row['hits'])
        stats['student_checks']+=len(guess)
        stats['students']+=1

if __name__=='__main__':
    counter=Counter()
    for s in SEEDS:
        z,table=byte_maps(s,counter)
        check_arms(s,0,('meet','fixed','random','guided'),table,counter)
        check_arms(s,SHIFT,('plain','recent','mined','cold'),table,counter)
        check_students(s,z,table,counter)
        print(s,'checked',flush=True)
    print(counter)
    (DIR/'audit.json').write_text(json.dumps(dict(counter),indent=2)+'\n')
