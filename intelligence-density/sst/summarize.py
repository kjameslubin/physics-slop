"""Audit saved metrics and build a flat table. Python standard library only."""
from pathlib import Path
from statistics import mean
import csv
import json
import math
import sys

GROUPS=("train","facts","prose","rephrased")
NAMES=["adam","gradient99","both99","sst99","sst90"]+[
    f"random{r}_{s}" for r in (99,90) for s in (11,22,33)]
LOW=["adam_3e-06","adam_1e-05","adam_3e-05"]


def read(root,name):
    return json.loads((root/(name+".json")).read_text())


def check_metrics(metrics,base):
    for key in GROUPS:
        row,ref=metrics[key],base[key]
        target=row["target_ids"]
        assert target==ref["target_ids"]
        assert all(len(row[k])==row["count"] for k in
                   ("top_ids","target_ids","token_nll","token_kl","sentence"))
        assert math.isclose(row["nll"],mean(row["token_nll"]),abs_tol=1e-8)
        assert math.isclose(row["kl"],mean(row["token_kl"]),abs_tol=1e-8)
        assert row["correct"]==sum(a==b for a,b in zip(row["top_ids"],target))
        assert row["changed"]==sum(a!=b for a,b in zip(row["top_ids"],ref["top_ids"]))
        assert row["kl"]>=-1e-5 and row["nll"]>=0


def summarize(root):
    base=read(root,"base")["baseline"]
    alt=read(root,"no_period/base")["baseline"]
    check_metrics(base,base)
    check_metrics(alt,alt)
    assert base["train"]["count"]==18 and alt["train"]["count"]==10
    assert base["facts"]["count"]==32 and base["rephrased"]["count"]==8
    assert base["prose"]["count"]==147
    period=set(base["train"]["target_ids"])-set(alt["train"]["target_ids"])
    assert len(period)==1
    paths=NAMES+["followup/"+n for n in LOW]+["no_period/"+n for n in ["adam","adam_1e-05","sst90"]]
    paths+=["followup/"+name for name in NAMES if read(root,name)["matched"] is None]
    rows=[]
    for name in paths:
        b=alt if name.startswith("no_period/") else base
        obj=read(root,name)
        loss=obj["loss"]
        assert math.isclose(loss[0],b["train"]["nll"],abs_tol=1e-5)
        assert len(loss)==obj["final"]["step"]+1
        if name.startswith("followup/") and obj["arm"]!="adam":
            first=read(root,obj["arm"])["loss"]
            assert all(math.isclose(x,y,rel_tol=1e-4,abs_tol=1e-5) for x,y in zip(first,loss))
            assert 60<len(loss)<=181
        else:
            assert len(loss)==61
        crossed=next((i for i,x in enumerate(loss) if x<=.05),None)
        assert crossed==(obj["matched"]["step"] if obj["matched"] else None)
        for which in ("final","matched"):
            m=obj[which]
            if m is None:
                continue
            check_metrics(m,b)
            assert math.isclose(m["train"]["nll"],loss[m["step"]],abs_tol=2e-6)
            u=m["update"]
            s,t=u["squared_norms"]
            assert math.isclose(u["norm"],math.sqrt(s))
            assert math.isclose(u["leakage"],math.sqrt(t/s))
            if obj["arm"].startswith(("sst","random","both")):
                assert u["leakage"]<.001
            target=b["facts"]["target_ids"]
            kept=sum(z==x==y for x,y,z in zip(b["facts"]["top_ids"],m["facts"]["top_ids"],target))
            rows.append(dict(run=name,record=which,lr=obj.get("lr",1e-4),step=m["step"],
                        train_nll=m["train"]["nll"],train_correct=m["train"]["correct"],
                        train_count=m["train"]["count"],prose_nll=m["prose"]["nll"],
                        prose_increase=m["prose"]["nll"]-b["prose"]["nll"],
                        prose_kl=m["prose"]["kl"],prose_changed=m["prose"]["changed"],
                        period_predictions=m["prose"]["top_ids"].count(next(iter(period))),
                        facts_correct=m["facts"]["correct"],kept=kept,
                        gained=m["facts"]["correct"]-kept,lost=b["facts"]["correct"]-kept,
                        rephrased=m["rephrased"]["correct"],norm=u["norm"],
                        relative_leakage=u["leakage"]))
    diag=read(root,"diagnostic")
    for name in ["adam","no_period/adam"]:
        b=alt if name.startswith("no_period/") else base
        data=read(root,name)["final"]
        for key in ["prose","facts"]:
            d=diag[name][key]
            excluded=set(b["train"]["target_ids"])
            assert set(d["forbidden"])==excluded
            assert not excluded.intersection(d["filtered_ids"])
            orig=b[key]["top_ids"]
            dest=data[key]["top_ids"]
            labels=b[key]["target_ids"]
            eligible=[i for i,y in enumerate(labels) if y==orig[i] and y not in excluded]
            assert eligible==d["eligible"]
            assert d["correct_unfiltered"]==[i for i in eligible if dest[i]==labels[i]]
            assert d["recovered"]==[i for i in eligible if dest[i]!=labels[i] and d["filtered_ids"][i]==labels[i]]
            assert d["still_wrong"]==[i for i in eligible if d["filtered_ids"][i]!=labels[i]]
    return rows


if __name__=="__main__":
    root=Path(sys.argv[1]) if len(sys.argv)>1 else Path("results")
    rows=summarize(root)
    with (root/"summary.csv").open("w",newline="") as f:
        writer=csv.DictWriter(f,fieldnames=list(rows[0]),lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    print("Verified all",len(rows),"endpoint records. Wrote summary.csv.")
    print("run, step, train NLL, prose increase, KL, fact retention / 19, total / 32")
    for r in rows:
        print(r["run"],r["record"],r["step"],*(round(r[k],6) for k in
              ("train_nll","prose_increase","prose_kl","kept","facts_correct")))
