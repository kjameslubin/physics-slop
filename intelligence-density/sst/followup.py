"""Exploratory follow-up. Preserve primary results and compare first crossings."""
import argparse
import json
import numpy as np
from experiment import Evaluator, Weights, MODEL, Path, basis_dict, run_arm, ARMS, STEPS, LR


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("cache",type=Path)
    parser.add_argument("--model",type=Path,default=MODEL)
    parser.add_argument("--out",type=Path,default=Path("results"))
    args=parser.parse_args()
    primary=args.out
    out=primary/"followup"
    out.mkdir(exist_ok=True)
    ev=Evaluator(Weights(args.model),args.cache)
    bases=basis_dict(args.cache)
    def save(name,row,lr):
        row["lr"]=lr
        (out/(name+".json")).write_text(json.dumps(row,allow_nan=False)+"\n")
    # Smaller rates test whether the unprojected arm simply overshoots.
    for lr in [1e-5,3e-5,3e-6]:
        print("Adam rate",lr,flush=True)
        save("adam_"+str(lr),run_arm("adam",ev,bases,lr=lr),lr)
    # All arms still short of the target after the main run get up to 180 steps.
    # Restart from scratch and verify that the initial 60 steps agree.
    for arm in sorted(ARMS,key=lambda a: a.startswith("random99")):
        main_run=json.loads((primary/(arm+".json")).read_text())
        if main_run["matched"] is None:
            row=run_arm(arm,ev,bases,steps=180,stop_on_match=True)
            np.testing.assert_allclose(row["loss"][:STEPS+1],main_run["loss"],rtol=1e-4,atol=1e-5)
            save(arm,row,LR)


if __name__=="__main__":
    main()
