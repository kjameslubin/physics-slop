"""Replay the learned edits and their controls on throwaway directories."""
import argparse
import json
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

import run as original


def measure():
    original.check_source()
    sys.path.insert(0, str(original.SRC))
    import confirm_edits as frozen

    row = original.read(original.SRC / "fresh-counts.json")["rows"][0]
    seed, case = row["seed"], row["scope"]
    original.require((seed, case, row["flip"]) == (9532742, "current", False), "wrong example")
    actions = original.read(original.SRC / "typed.json")["I"]["actions"]
    codes = row["search"]["programs"]
    ps = [frozen.vm.compile_words(frozen.PAIR, words) for words in codes]
    original.require(len(actions) == 8 and actions[-1][0] == "mkdir", "last edit changed")
    original.require(len(ps) == 107, "candidate set changed")
    result = {}
    with TemporaryDirectory(prefix="counts-") as tmp:
        root = Path(tmp)
        source, dirs, suffix = frozen.fixture(root / "base", seed, 0, False, "counts")
        where = frozen.focus(source, ps)
        original.require(source.root.joinpath(*where) == dirs[case], "wrong location")
        snapshots = original.snapshot(dirs[case])
        # Verify each program using independent filesystem counts on the same 24 check trees.
        valid = set(range(len(ps)))
        for i in range(24):
            disk, roots, ext = frozen.protocol.test(root / ("trial" + str(i)), seed + 54000, i, False)
            want = original.independent(roots[case], ext)[2]
            valid = {j for j in valid if frozen.predict(disk, ps[j]) == ("I", want)}
        original.require(sorted(valid) == row["valid"]["total"], "24-check result differs")
        for key, changes in (("original", []), ("original-plus-folder", actions[-1:]),
                             ("seven", actions[:-1]), ("eight", actions)):
            disk = frozen.mutate(root / key, source, where, changes)
            folder = disk.root.joinpath(*where)
            counts = original.independent(folder, suffix)
            predictions = [frozen.predict(disk, p) for p in ps]
            if key == "eight":
                frozen_predictions = row["arms"]["typed"]["pred"]
                original.require([list(t) if t else None for t in predictions] == frozen_predictions,
                                 "the final predictions differ from the saved run")
            matching = {j for j, item in enumerate(predictions) if item == ("I", counts[2])}
            result[key] = dict(counts=counts, matches=len(matching), failed_checks=len(matching-valid),
                               names=original.snapshot(folder))
        original.require(snapshots == original.snapshot(dirs[case]), "source changed")
    for before, after in (("seven", "eight"), ("original", "original-plus-folder")):
        a, b = result[before], result[after]
        changes = set(a["names"]) ^ set(b["names"])
        original.require(len(changes) == 1 and next(iter(changes)).endswith("/"), "only add an empty folder")
        original.require(b["counts"] == [a["counts"][0] + 1, *a["counts"][1:]], "unexpected count")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    result = measure()
    if args.json:
        print(json.dumps(result))
        return
    edited, extra = True, False
    while True:
        case = ("eight" if extra else "seven") if edited else ("original-plus-folder" if extra else "original")
        data = result[case]
        a, b, c, d = data["counts"]
        print()
        print(("Seven edits" if edited else "Original") + (" + empty folder" if extra else ""))
        print(f"Top-level items {a}   Top-level files {b}   All files {c}   All .txt files {d}")
        print(f"{data['matches']} of 107 programs return {c}. Of those, {data['failed_checks']} fail at least one of 24 other checks.")
        if not sys.stdin.isatty():
            break
        try:
            choice = input("[Enter] Toggle empty folder   [o] Switch original/edited   [f] List files   [q] Quit   ").strip().lower()
        except (EOFError, KeyboardInterrupt):
            break
        if choice == "q":
            break
        if choice == "":
            extra = not extra
        elif choice == "o":
            edited = not edited
            extra = False
        elif choice == "f":
            print(*[repr(name) for name in data["names"]], sep="  ")


if __name__ == "__main__":
    main()
