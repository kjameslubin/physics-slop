"""Read the sealed pilots. All output goes to this directory."""
from pathlib import Path
import sys,json,hashlib,random,tempfile
from collections import Counter,defaultdict
from concurrent.futures import ProcessPoolExecutor
from time import perf_counter
OUT=Path(__file__).resolve().parent
REVIEW=OUT.parent/'search-allocation-review'
SRC=OUT.parent/'search-allocation'
sys.path.insert(0,str(REVIEW))
import compare as c
from compare import f,vm,BASE,PAIR,advance,consume,start,stream,CAP
from allocate import Evidence
import position
def read(k):return json.loads((OUT/k).read_text())
def save(k,v):(OUT/k).write_text(json.dumps(v,indent=1)+'\n')
def digest(k):return hashlib.sha256((OUT/k).read_bytes()).hexdigest()
