"""Copy only the inputs to a fresh local build directory."""
import shutil
from pathlib import Path
import sys
root=Path(__file__).resolve().parent
dest=Path(sys.argv[1])
if any(dest.iterdir()):raise SystemExit('Build directory must be empty')
shutil.copyfile(root/'Dockerfile',dest/'Dockerfile')
for folder,names in [
    ('observed-ops','machine.py vocabulary.py episodes.py results/weights.npz results/library.json'),
    ('grep-count','engine.py cases.py train.py probe.py evaluate.py ablate.py compose.py learned_count.py verify.py container_run.py')
]:
    for name in names.split():
        target=dest/folder/name
        target.parent.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(root.parent/folder/name,target)
