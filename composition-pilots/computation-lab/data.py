"""Extract integer incidence tables. Nothing from file contents or author metadata."""
from pathlib import Path
import subprocess,sys,json,random

ROOT=Path(__file__).resolve().parent

def extract(repo):
    cmd=['git','--no-optional-locks','-C',repo,'--no-pager','log','--reverse','--topo-order','--no-merges',
         '--format=@@%H','--name-only','--no-ext-diff','--no-textconv','--no-show-signature','--no-renames',
         '-z','HEAD','--','*.hs','*.ts','*.tsx','*.sol','*.js']
    batches=[]
    for token in subprocess.check_output(cmd).split(b'\0'):
        if token.startswith(b'@@') and len(token)==42:batches.append([])
        elif token:batches[-1].append(token.lstrip(b'\n'))
    return [batch for batch in batches if batch]

def encode(batches,seed):
    # Independent code books. Use sampled labels from a shared pool to obscure column types.
    ids={};rows=[]
    def label(kind,key):
        return ids.setdefault((kind,key),len(ids))
    for i,batch in enumerate(batches):
        assert len(batch)==len(set(batch))
        for p in batch:
            rows.append([label(0,p.rpartition(b'/')[0]),label(1,i),label(2,p),label(3,p.rsplit(b'.',1)[1])])
    permutation=list(range(1,len(ids)+1))
    random.Random(seed).shuffle(permutation)
    return [[permutation[a] for a in row] for row in rows]

if __name__=='__main__':
    batches=extract(sys.argv[1])
    splits=[batches[:256],batches[256:2304],batches[2304:]]
    for i,(key,part) in enumerate(zip(['fit','tune','test'],splits)):
        rows=encode(part,881+i)
        print(key,len(part),len(rows),len({r[2] for r in rows}))
        (ROOT/(key+'.json')).write_text(json.dumps(rows,separators=(',',':'))+'\n')
