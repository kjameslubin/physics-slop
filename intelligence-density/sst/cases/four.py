"""Exact four-coordinate example. Compare Adam with the projected Adam step."""
from pathlib import Path
import sys
import numpy as np
sys.path.insert(0,str(Path(__file__).resolve().parent.parent))
from experiment import Project, adam_step


def run(case,sst,swapped=False,lr=.04,steps=200):
    old=np.array([[1.,0.,s*.6,0.] for s in (-1,1)])  # y*x, each sign equally likely
    new=np.array([-4.,0.,0.,1.] if case=="tail" else [0.,-3.,0.,0.])
    w=np.diag([4.,3.,2.,1.])
    h=1/np.diag(w)
    if swapped:
        w=w[:,[0,3,2,1]].copy()
    np.testing.assert_allclose(h@w,np.ones(4))
    u,s,vh=np.linalg.svd(w)
    m,v=np.zeros_like(w),np.zeros_like(w)
    project=Project({"W":(u,vh.T)},.99)
    first=None
    trajectory=[]
    blocked=sst and ((case=="principal")!=swapped)
    for t in range(steps+1):
        a,b,d,c=h@w
        trajectory.append(h@w)
        prior=old@w.T@h
        margin=h@w@new
        if t==0:
            np.testing.assert_allclose(prior,[.4,1.6])
            assert margin==-3
        if sst or case=="principal":
            np.testing.assert_allclose(prior,[.4,1.6])
        if blocked:
            assert margin==-3
        if case=="tail" and not sst:
            assert 1-a>=c-1-1e-12 and c>=1
            if margin>0:
                assert a<.4 and (prior>0).sum()<=1
        if first is None and margin>0:
            first=(t,round(float(margin),6),round(float(min(prior)),6),float((prior>0).mean()))
        if t<steps:
            g=-np.outer(h,new)/(1+np.exp(margin))
            step=adam_step(g,m,v,t+1,lr)
            w+=project("W",step) if sst else step
    assert (first is None)==blocked
    return first,trajectory


if __name__=="__main__":
    print("First positive new margin. Step, new margin, minimum old margin, old accuracy")
    for case in ("tail","principal"):
        for sst in (False,True):
            first,traj=run(case,sst)
            alt,other=run(case,sst,True)
            if not sst:
                np.testing.assert_allclose(traj,other,atol=1e-12,rtol=0)
            print(case,"SST" if sst else "SFT","original",first,"swapped",alt)
