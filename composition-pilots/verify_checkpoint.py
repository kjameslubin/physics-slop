"""Recount the December 17 tables. Use --replay to run the original solvers too."""
import argparse
import csv
import io
import json
import subprocess
import sys
from contextlib import redirect_stdout
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def read(name):
    return json.loads((ROOT / name).read_text())


def rows(name, delimiter=","):
    with (ROOT / name).open(newline="") as source:
        return list(csv.DictReader(source, delimiter=delimiter))


def directory_questions():
    # Each interpretation gets its own answer, with one candidate list per block.
    expected = {"lists": (80, 80, 80, 80), "counts": (32, 64, 0, 40),
                "scalar": (48, 64, 0, 0)}
    print("Family   First match (fixed, saved)   All matches pass (fixed, saved)")
    for family, target in expected.items():
        blocks = read(f"experimental-design/fresh-{family}.json")["rows"]
        assert len(blocks) == 16
        totals = [0] * 4
        for index, block in enumerate(blocks):
            for j, method in enumerate(("fixed", "typed")):
                arm = block["arms"][method]
                assert arm["answers"].keys() == block["valid"].keys()
                assert len(arm["pred"]) == len(block["search"]["programs"])
                for task, answer in arm["answers"].items():
                    ids = [i for i, prediction in enumerate(arm["pred"]) if prediction == answer]
                    assert ids and ids[0] == arm["choices"][task]
                    passing = [i in block["valid"][task] for i in ids]
                    totals[j] += passing[0]
                    totals[j + 2] += all(passing)
                    if family == "scalar" and method == "typed":
                        assert passing[0] and not passing[-1]
                    if family == "counts" and index == 0 and method == "typed" and task == "total":
                        assert answer == ["I", 10] and len(ids) == sum(passing) == 30
        assert tuple(totals) == target
        print(f"{family:8} {totals[:2]!s:28} {totals[2:]}")


def sift():
    sys.path.insert(0, str(ROOT / "argv-lab"))
    import lab
    lesson = (ROOT / "sift-lab/lesson.txt").read_text().splitlines()
    teach = [line for line in lesson if line.startswith("teach ")]
    learner = lab.Lab(lab.bundled())  # No run directory or exam.
    with redirect_stdout(io.StringIO()):
        for line in teach[:-1]:
            learner.handle(line)
    saved = rows("argv-lab/runs/run-002/progress.tsv", "\t")
    assert [s.count for s in learner.states[1:]] == [int(r["candidates"]) for r in saved]
    before = learner.state
    assert learner.states[0].count == 29_962_240 and before.count == 1
    request = lab.parse(["-cv", "apple", "basket.txt"], learner.files)
    assert before.lead.predict(request) == "2\n"
    assert learner.space.fit(before, request, "pear\nbanana\n") is None
    print("Sift: 1 program predicts 2. None can return pear and banana.")


def streams(replay):
    tests = rows("composition-review/replication-scores.csv")
    pairs = {(int(r["model"]), r["mode"], int(r["task"])): r for r in tests
             if r["limit"] == "1024"}
    assert len(pairs) == 1160
    passes = []
    costs = {}
    for mode, expected in (("plain", 234475552), ("mined", 53273664)):
        group = [r for r in pairs.values() if r["mode"] == mode]
        assert len(group) == 580 and sum(int(r["steps"]) for r in group) == expected
        passes.append({(r["model"], r["task"]) for r in group if r["passed"] == "1"})
        print(mode, len(passes[-1]), "passes and", expected, "transitions")
        for level in ("short", "middle", "deep", "unrelated"):
            subset = [r for r in group if r["level"] == level]
            costs[mode, level] = sum(int(r["steps"]) for r in subset)
            print(" ", level, sum(int(r["passed"]) for r in subset), "/", len(subset),
                  "transitions", costs[mode, level], "recorded seconds",
                  round(sum(float(r["seconds"]) for r in subset), 3))
    assert passes[0] == passes[1] and len(passes[0]) == 579
    for level in ("short", "middle"):
        assert costs["plain", level] == costs["mined", level]
    assert costs["plain", "deep"] - costs["mined", "deep"] == 186188128
    assert costs["mined", "unrelated"] - costs["plain", "unrelated"] == 4986240
    def unrelated_steps(model, method):
        return sum(int(r["steps"]) for (m, mode, _), r in pairs.items()
                   if m == model and mode == method and r["level"] == "unrelated")

    for model in {key[0] for key in pairs}:
        assert unrelated_steps(model, "mined") > unrelated_steps(model, "plain")
    if replay:
        sys.path.insert(0, str(ROOT / "composition-review"))
        from replication import SEEDS, fit_new, score, set_limit
        set_limit(1024)
        for model in SEEDS:
            for mode in ("plain", "mined"):
                for r in score(list(fit_new(model, 1024, mode))):
                    key = (model, mode, r["task"])
                    old = pairs.pop(key)
                    for field in ("steps", "checks", "hit", "correct", "passed"):
                        assert int(old[field]) == r[field], (key, field)
                    code = list(r["program"]) if r["program"] is not None else None
                    assert code == json.loads(old["program"] or "null"), key
            print("Replayed both searches for model", model, flush=True)
        assert not pairs


def query():
    sys.path.insert(0, str(ROOT / "computation-lab/smaller"))
    from search import Teacher, batch, learn
    from basis import CURSOR, Machine
    data, files = batch("fit", 721)
    result = learn(data, files, Teacher(data), ops=CURSOR, depth=20, verbose=False)
    saved = read("computation-lab/smaller/cursor.json")
    for key in ("program", "rounds", "proposals", "verifier_queries"):
        assert json.loads(json.dumps(result[key])) == saved[key], key
    data, files = batch("test", 723)
    machine, teacher = Machine(data, indexed=(1, 2)), Teacher(data)
    assert len(files) == 11982
    for file in files:
        assert machine.run(result["program"], file) == teacher.run(file), file
    print("Rebuilt the 18 instructions. All 11,982 ordered results match SQLite.")


if __name__ == "__main__":
    if not __debug__:
        sys.exit("Run without Python optimization to enable verification.")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--replay", action="store_true", help="Also run stream and Unix searches")
    args = parser.parse_args()
    directory_questions()
    sift()
    sys.stdout.flush()
    # The two labs use different modules named machine. Run the query in isolation.
    subprocess.run([sys.executable, "-B", "-c", "from verify_checkpoint import query; query()"],
                   cwd=ROOT, check=True)
    streams(args.replay)
    if args.replay:
        log = subprocess.check_output([sys.executable, "-B", "composition-overview/check.py"],
                                      cwd=ROOT, text=True)
        assert log == (ROOT / "composition-overview/checks.txt").read_text()
        print("Matched the recorded Unix replay and the review counts.")
