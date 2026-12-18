"""Bytewise comparisons with the teacher. Does not write or alter any model."""
import hashlib
from train import ROOT,load,save
from worlds import generated,installed,make,observe,stream,variants,opts
from language import apply
from collections import Counter
from contextlib import nullcontext
from time import perf_counter

stages=['independent','ordered','single-corrected','model']
def fingerprint():
    return {s:hashlib.sha256((ROOT/(s+'.json')).read_bytes()).hexdigest() for s in stages}

def run():
    start=perf_counter()
    hashes=fingerprint()
    programs={stage:load(stage+'.json') for stage in stages}
    records=[];sample={};errors=[];plain=Counter()
    tests=[('fixture',label,make(contents)) for label,contents in generated()]
    tests.extend(('installed','package',nullcontext(path)) for path in installed())
    for index,(family,label,source) in enumerate(tests):
        with source as path:
            table=list(stream(path))
            case=dict(family=family,case=label,n=len(table),score={})
            for keys in variants():
                expected=observe(path,keys)
                if not keys:
                    plain['raw']+=expected==b''.join(r[0]+b'\n' for r in table)
                    plain['sorted']+=expected==b''.join(r[0]+b'\n' for r in sorted(table))
                    plain['visible_native_order']+=expected==b''.join(r[0]+b'\n' for r in table if r[0][:1]!=b'.')
                if label=='example' and keys in ('','0','1','2','3','123','0123'):
                    sample[opts(keys) or 'plain']=apply(programs['model'],keys,table).decode()
                score=[apply(programs[tag],keys,table)==expected for tag in stages]
                case['score'][opts(keys) or 'plain']=score
                if not score[-1]:errors.append([index,opts(keys)])
            records.append(case)
    counts=[]
    for family in ('fixture','installed','all'):
        subset=[case for case in records if family=='all' or case['family']==family]
        for group in ('plain','single','mixed','all'):
            items=[v for case in subset for k,v in case['score'].items()
                   if group=='all' or group==('plain' if k=='plain' else 'single' if len(k)==1 else 'mixed')]
            counts.append(dict(family=family,group=group,cases=len(items),
                               exact={s:sum(v[i] for v in items) for i,s in enumerate(stages)}))
    assert fingerprint()==hashes
    log=dict(frozen_sha256=hashes,stages=stages,totals=counts,plain_controls=dict(plain),
             fresh_directories=len(records),example=sample,misses=errors,
             elapsed_s=perf_counter()-start,records=records)
    save('results.json',log)
    print(*counts,sep='\n')
    print(log['plain_controls'],sample,'misses',len(errors),errors[:6])
if __name__=='__main__':run()
