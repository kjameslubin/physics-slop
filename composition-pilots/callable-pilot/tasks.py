"""The simulator defines the tasks. Only encoded inputs and endpoint labels go to the learner."""
from learner import np
from machine import SEEDS,op
BUDGETS=(4,8,16,64,256,1024)
TEST=4096
TASKS={'E':(0,5,2),'F':(0,5,2,4,1,4,3),'G':(1,2,4,0,5,3,4)}

def draw(seed):
    ids=np.random.default_rng(412010+seed).choice(2**24,3*(1024+TEST)+16384,replace=False)
    triples=((ids[:,None]>>np.array([0,8,16]))&255)
    data={}
    for i,t in enumerate(TASKS):
        start=i*(1024+TEST)
        data[t]=triples[start:start+1024]
        data[t+'test']=triples[start+1024:start+1024+TEST]
    data['aux']=triples[-16384:]
    return data

def target(task,rows):
    x,u,v=rows.T
    for a in TASKS[task]:
        x=op(a//2,x,(u,v)[a%2])
    return x

def encode(lib,rows):
    return tuple(lib.z[idx] for idx in rows.T)
