"""Post-hoc diagnostic. Remove all answer token types from the candidate vocabulary."""
import argparse
import json
from collections import Counter
from pathlib import Path
import numpy as np
from experiment import Evaluator, Weights, MODEL, basis_dict, run_arm, forward, readout
from qwen import Tokenizer


class Diagnostic(Evaluator):
    def evaluate(self,w):
        report=super().evaluate(w)
        forbidden=np.unique(self.data["train"][1][2])
        for name in ("facts","prose"):
            x,idx=self.data[name]
            _,logp=readout(forward(x,w),idx,self.norm,self.vocab)
            target=idx[2]
            base=self.ref[name]
            original=base.argmax(-1)
            keep=(original==target)&~np.isin(target,forbidden)
            pred=logp.argmax(-1)
            banned=np.isin(pred,forbidden)
            logp[:,forbidden]=-np.inf
            filtered=logp.argmax(-1)
            regained=keep&(pred!=target)&(filtered==target)
            report[name]["diagnostic"]={
                "forbidden":forbidden.tolist(),
                "eligible":np.where(keep)[0].tolist(),
                "correct_unfiltered":np.where(keep&(pred==target))[0].tolist(),
                "recovered":np.where(regained)[0].tolist(),
                "still_wrong":np.where(keep&(filtered!=target))[0].tolist(),
                "filtered_ids":filtered.tolist(),
                "unfiltered_histogram":dict(Counter(pred.tolist())),
                "banned_count":int(banned.sum())}
        return report


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("cache",type=Path)
    p.add_argument("--model",type=Path,default=MODEL)
    p.add_argument("--out",type=Path,default=Path("results"))
    args=p.parse_args()
    ev=Diagnostic(Weights(args.model),args.cache)
    tok=Tokenizer.from_file(str(args.model/"tokenizer.json"))
    bases=basis_dict(args.cache)
    data={}
    for name in ["adam","no_period/adam"]:
        if name.startswith("no_period"):
            x,idx=ev.data["train"]
            keep=[tok.decode([int(y)])!="." for y in idx[2]]
            ev.data["train"]=x,idx[:,keep]
            ev.ref.pop("train")
            ev.baseline=ev.evaluate(ev.w)
        recorded=json.loads((args.out/(name+".json")).read_text())
        repeat=run_arm("adam",ev,bases)
        np.testing.assert_allclose(recorded["loss"],repeat["loss"],rtol=1e-4,atol=1e-5)
        data[name]={}
        for k in ("facts","prose"):
            assert recorded["final"][k]["top_ids"]==repeat["final"][k]["top_ids"]
            row=repeat["final"][k]["diagnostic"]
            data[name][k]=row
            print(name,k,[(key,len(row[key])) for key in ("eligible","correct_unfiltered","recovered","still_wrong")])
    ids={t for row in data.values() for t in row["facts"]["forbidden"]}
    data["token_text"]={t:tok.decode([t]) for t in sorted(ids)}
    (args.out/"diagnostic.json").write_text(json.dumps(data,indent=2)+"\n")
