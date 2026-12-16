"""Exploratory ablation. Drop the period from the training loss on all eight items."""
import argparse
import json
import numpy as np
from experiment import Evaluator, LR, basis_dict, run_arm
from qwen import MODEL, Path, Tokenizer, Weights


def main():
    p=argparse.ArgumentParser()
    p.add_argument("cache",type=Path)
    p.add_argument("--model",type=Path,default=MODEL)
    p.add_argument("--out",type=Path,default=Path("results"))
    args=p.parse_args()
    ev=Evaluator(Weights(args.model),args.cache)
    tok=Tokenizer.from_file(str(args.model/"tokenizer.json"))
    x,idx=ev.data["train"]
    keep=np.array([tok.decode([int(y)])!="." for y in idx[2]])
    assert sum(~keep)==8 and list(idx[0,~keep])==list(range(8))
    # Positions after the last scored token cannot affect it in a causal model.
    ev.data["train"]=x,idx[:,keep]
    ev.ref.pop("train")
    ev.baseline=ev.evaluate(ev.w)
    bases=basis_dict(args.cache)
    folder=args.out/"no_period"
    folder.mkdir(exist_ok=True)
    (folder/"base.json").write_text(json.dumps({"baseline":ev.baseline},allow_nan=False)+"\n")
    for arm,lr in [("adam",LR),("adam",1e-5),("sst90",LR)]:
        row=run_arm(arm,ev,bases,lr=lr)
        row["lr"]=lr
        name=arm if lr==LR else arm+"_"+str(lr)
        (folder/(name+".json")).write_text(json.dumps(row,allow_nan=False)+"\n")


if __name__=="__main__":
    main()
