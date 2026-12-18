"""Only this evaluator sees the command name. One path per case, exact bytes and status."""
import os
from pathlib import Path
from sysconfig import get_path
import subprocess
import random
import hashlib
from engine import Demo

MODES=('fixed','basic')
TRAIN=[
    (b'ax\nx!\nnn\nx\n','x'),
    (b'xx\nn\nx.x','x'),
    (b'rain\nfog\n','z'),
    (b'x\nx.\nz\n','.'),
    (b'txt\naxt\nax\n','^a'),
    (None,'missing')
]
def put(root,data):
    path=root/'input'
    if data is None:
        path.unlink(missing_ok=True)
    else:path.write_bytes(data)
    return path

def utility(path,pattern,mode,count=True):
    argv=['grep']+(['-F'] if mode=='fixed' else [])+(['-c'] if count else [])+['-e',pattern,path.name]
    p=subprocess.run(argv,cwd=path.parent,env={'LC_ALL':'C','PATH':'/usr/bin:/bin'},capture_output=True)
    return p.stdout,p.returncode

def demos(root,mode):
    return [Demo(data,pat,utility(put(root,data),pat,mode)) for data,pat in TRAIN]
