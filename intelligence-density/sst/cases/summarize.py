"""Recompute selections and scores from saved measurements with the standard library."""
from collections import Counter
import csv
import json
import math
from pathlib import Path
from statistics import mean
import sys
from common import key


def read(p):
    return json.loads(p.read_text())


def write(p,rows):
    with p.open("w",newline="") as f:
        writer=csv.DictWriter(f,list(rows[0]),lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def joint(z):
    return z["new_acc"]>=.8 and z["old_acc"]>=.95


def controlled(root):
    summary=[]
    ends=[]
    for name in ("limits","cue","wide"):
        data=read(root/(name+".json"))
        methods=["sft","sst90","sst99"]+([] if name=="wide" else ["refresh90","random90"])
        seeds=range(12) if name=="limits" else range(100,112)
        rates=(.0001,.0005,.002,.01,.04)
        assert len(data)==2*len(methods)*12
        for case in ("tail","principal"):
            for method in methods:
                rows=[r for r in data if r["case"]==case and r["method"]==method]
                assert sorted(r["seed"] for r in rows)==list(seeds)
                for r in rows:
                    dev=r["validation"]
                    assert [(x["lr"],x["step"]) for x in dev]==[(a,b) for a in rates for b in range(5,61,5)]
                    assert r["chosen"]==min(dev,key=key)
                    for x in dev+[r["test"]]:
                        assert all(math.isfinite(a) and a>=0 for a in x.values())
                        if method in ("sst90","sst99"):
                            assert x["old_kl"]<1e-10 and x["old_acc"]==1
                            if case=="principal":
                                assert x["new_acc"]==0
                idx=dict(design=name,case=case,method=method)
                metrics={k:mean(r["test"][k] for r in rows) for k in rows[0]["test"]}
                summary.append(dict(**idx,**metrics,
                      joint=sum(joint(r["test"]) for r in rows),
                      any_joint_dev=sum(any(map(joint,r["validation"])) for r in rows),
                      min_old=min(r["test"]["old_acc"] for r in rows),
                      max_old=max(r["test"]["old_acc"] for r in rows)))
                for rate in rates:
                    sample=[x for r in rows for x in r["validation"] if x["step"]==60 and x["lr"]==rate]
                    assert len(sample)==12
                    ends.append(dict(**idx,lr=rate,joint=sum(map(joint,sample)),
                                     **{k:mean(x[k] for x in sample) for k in metrics}))
    write(root/"controlled.csv",summary)
    write(root/"fixed_step.csv",ends)
    print("Verified 312 selections from 18,720 controlled validation checks.")


def close(a,b):
    assert math.isclose(a,b,abs_tol=1e-10,rel_tol=1e-8),(a,b)


def qwen(root,repeat,r10=False):
    data=read(root/"test.json")
    val=read(root/"validation.json")
    chosen=read(root/"selected.json")
    base=data["base"]
    rates=(1e-5,2e-5,5e-5,1e-4,2e-4,5e-4,1e-3) if repeat else (1e-5,5e-5,1e-4,5e-4)
    checks={"":.8,"-strict":1.} if repeat else {"":.8}
    matches={}
    for method in (("r10",) if r10 else ("sft","sst90","sst99")):
        dev=[v for v in val if v["method"]==method]
        assert [(x["lr"],x["step"]) for x in dev]==[(a,b) for a in rates for b in range(6,37,6)]
        for v in dev:
            assert len(v["new_hits"])==len(v["new_nll"])==64
            assert len(v["old_kl_tokens"])==68 and len(v["batch_loss"])==6
            close(mean(v["new_hits"]),v["new_acc"])
            close(mean(v["new_nll"]),v["new_loss"])
            close(mean(v["old_kl_tokens"]),v["old_kl"])
        for suffix,target in checks.items():
            name=method+suffix
            matches[name]=min(dev,key=lambda x:key(x,target))
            assert matches[name]==chosen[name]
        passes=0
        for row in dev:
            if row["step"]==36:
                matches[f"{method}-{row['lr']}"]=row
                passes+=row["new_acc"]>=.8 and row["old_kl"]<=.25
        print(root.name,method,"joint validation rates at step 36",passes,"of",len(rates))
    assert set(data)==set(matches)|{"base"}
    assert sum(base["facts"]["hits"])==19
    table=[]
    for name,row in data.items():
        for group,n in (("facts",32),("new",128),("old",147)):
            r=row[group]
            assert len(r["truth"])==len(r["pred"])==len(r["hits"])==len(r["nll"])==n
            assert r["truth"]==base[group]["truth"]
            assert r["hits"]==[int(a==b) for a,b in zip(r["truth"],r["pred"])]
            close(r["acc"],mean(r["hits"]))
            close(r["loss"],mean(r["nll"]))
        assert sorted(Counter(row["new"]["truth"]).values())==[32]*4
        close(mean(row["old"]["token_kl"]),row["old"]["kl"])
        prev=base["facts"]["hits"]
        keep=sum(a*b for a,b in zip(prev,row["facts"]["hits"]))
        codes=set(row["new"]["truth"])
        code_errors=sum(a and not b and pred in codes for a,b,pred in
                        zip(prev,row["facts"]["hits"],row["facts"]["pred"]))
        v=matches.get(name,{})
        if name in chosen and v["step"]==36:
            assert row==data[f"{v['method']}-{v['lr']}"]
        table.append(dict(name=name,lr=v.get("lr"),step=v.get("step",0),
            val_acc=v.get("new_acc"),val_kl=v.get("old_kl"),hits=sum(row["new"]["hits"]),
            new_loss=row["new"]["loss"],old_kl=row["old"]["kl"],old_loss=row["old"]["loss"],
            retained=keep,fact_total=sum(row["facts"]["hits"]),fact_loss=row["facts"]["loss"],
            lost_to_bay_code=code_errors))
    write(root/"qwen.csv",table)
    print("Verified",len(val),"validation checks and",len(table),"Qwen rows.")


if __name__=="__main__":
    root=Path(sys.argv[1] if len(sys.argv)>1 else "results")
    controlled(root)
    qwen(root,False)
    qwen(root/"repeat",True)
    qwen(root/"r10",False,True)
    original=read(root/"validation.json")
    r10=read(root/"r10"/"validation.json")
    for row in r10:
        if row["step"]==6:
            assert dict(row,method="sst99") in original
    assert read(root/"test.json")["base"]==read(root/"r10"/"test.json")["base"]
    print("The first six steps and the base tests agree for fixed 99% and refreshed 99%.")
