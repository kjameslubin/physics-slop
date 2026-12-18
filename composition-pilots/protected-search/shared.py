"""Use the original stream machine and data interfaces without editing them."""
import sys, json, hashlib, random
from pathlib import Path
from collections import Counter
from time import perf_counter
import numpy as np
HOME=Path(__file__).resolve().parent
OLD=HOME.parent/'learned-questions'
sys.path.insert(0,str(OLD))
from core import engine as E, vocabularies, policy, read as oldread, predict, decode
import qsets as Q
from suites import suite, specs, oracle, guard_cases, input_record
from verify_unix import reference, amendment
from stress import stress_cases
def ms():return perf_counter()*1000
def save(name,what):(HOME/name).write_text(json.dumps(what,indent=1,sort_keys=True)+'\n')
def load(name):return json.loads((HOME/name).read_text())
def digest(v):return hashlib.sha256(repr(v).encode()).hexdigest()
def expand(seq):return tuple(a for item in seq for a in item)
def groups(path):
    parts=[]
    for op in path:
        if op in ('has','prefix','suffix','equal','keep','reject'):parts[-1]+=(op,)
        else:parts.append((op,))
    assert all(x in E.ROW+E.INT for x in parts)
    return tuple(parts)
