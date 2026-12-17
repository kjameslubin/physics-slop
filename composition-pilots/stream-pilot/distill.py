"""A deployment check. Triggers depend only on accumulated call traffic."""
from engine import *
import csv,math
SIZE=[96,96,96,32]
TEACH=4096
CHECK=2048
FW=21504
STUDENT=FW+8192
TRAIN=(3*FW-96*96)*TEACH*20
def threshold(n):
    teacher=35840*n
    return math.ceil((TRAIN+(TEACH+CHECK)*teacher+CHECK*STUDENT)/(teacher-STUDENT))

def attempt(e,seed,key,p,index,used,trigger):
    rng=np.random.default_rng([18329,seed,key])
    examples=rng.integers(0,65536,(3,TEACH+CHECK),dtype=np.uint16)
    now=perf_counter()
    x=np.hstack([e.code(r) for r in examples])
    teacher=e.run(p,examples)
    y=e.code(teacher)
    par,meta=train(SIZE,x[:TEACH],y[:TEACH],4100*seed+key,20,128,.003)[20]
    assert meta['training_macs']==TRAIN
    h=model(par,x[TEACH:])
    def near(a):
        return np.argmax(a@e.z.T-.5*np.square(e.z).sum(1),axis=1)
    pred=(near(h[:,:16])<<8)|near(h[:,16:])
    correct=int((pred==teacher[TEACH:]).sum())
    seconds=perf_counter()-now
    np.savez(DIR/f'student-{seed}-{key}.npz',**{f'w{i}':v for i,v in enumerate(par)})
    return dict(seed=seed,token=key*2,body=' '.join(map(str,p)),task=index+1,
            threshold=threshold(len(p)),uses=used,trigger=int(trigger),
            hits=correct,n=CHECK,accuracy=correct/CHECK,qualifies=int(correct>=.99*CHECK),
            macs=TRAIN+CHECK*STUDENT,teacher_steps=(TEACH+CHECK)*len(p),
            uncached_macs=TRAIN+CHECK*STUDENT+(TEACH+CHECK)*35840*len(p),seconds=seconds)

def replay(s):
    records=json.loads((DIR/f'choices-guided-{s}.json').read_text())
    e=Engine(s)
    heat=Counter()
    attempted=set()
    attempts=[]
    for j,r in enumerate(records):
        for tok,count in r['heat'].items():
            key=int(tok)
            heat[key]+=count
            p=r['library'][key-3]
            if key not in attempted and heat[key]>=threshold(len(p)):
                attempts.append(attempt(e,s,key,p,j,heat[key],True))
                attempted.add(key)
    if not attempts and heat:
        k=heat.most_common(1)[0][0]
        attempts.append(attempt(e,s,k,records[-1]['library'][k-3],115,heat[k],False))
    for a in attempts:
        a['future_calls']=heat[a['token']//2]-a['uses']
    print(s,len(attempts),sum(a['qualifies'] for a in attempts),round(sum(a['seconds'] for a in attempts),3),flush=True)
    return attempts

if __name__=='__main__':
    out=[r for seed in SEEDS for r in replay(seed)]
    with (DIR/'jit.csv').open('w',newline='') as f:
        w=csv.DictWriter(f,fieldnames=out[0]);w.writeheader();w.writerows(out)
