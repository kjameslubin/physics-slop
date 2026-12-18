"""Post-hoc search over whole frozen streaming commands and byte adapters."""
from itertools import product
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory
import json

from engine import ROOT,execute,read_source
from cases import put,utility,MODES
from evaluate import tests
from train import save

COMMANDS=('cat','first','grep','wc')
ADAPTERS=('unchanged','strip','appendLF','lines')
RETURNS=('last','first','min','max')

def call(src,op,pattern,data):
    if op in COMMANDS:return execute(src[op],pattern,data=data)[0]
    assert data is not None
    if op=='strip':return data.strip(),None
    if op=='appendLF':return data+b'\n',None
    if op=='lines':
        # Normalize each LF-delimited record, including a final partial one.
        return data+(b'\n' if data and not data.endswith(b'\n') else b''),None
    raise ValueError(op)

def pipeline(src,key,data,pattern):
    actions,join,abort=key
    codes=[]
    for op in actions:
        data,rc=call(src,op,pattern,data)
        if rc is None:continue
        codes.append(rc)
        if abort and rc>=2:return data,rc
    rc={'first':codes[0],'last':codes[-1],'min':min(codes),'max':max(codes)}[join]
    return data,rc

def candidates(adapters):
    for n in (1,2):
        for choices in product(COMMANDS,repeat=n):
            if n==1:
                yield (choices,'last',False)
            else:
                for adapter in adapters:
                    ops=choices if adapter=='unchanged' else (choices[0],adapter,choices[1])
                    for ret,abort in product(RETURNS,[False,True]):yield ops,ret,abort

def main():
    src,sha=read_source()
    lib=json.loads((ROOT/'frozen.json').read_text())
    assert lib['weights_sha256']==sha
    report={}
    for mode in MODES:
        demos=lib['examples'][mode]
        report[mode]={}
        for label,allowed in [('bytes',('unchanged',)),('adapters',ADAPTERS)]:
            matched=[]
            count=0
            for spec in candidates(allowed):
                count+=1
                if all(pipeline(src,spec,d['input'].encode() if d['input'] is not None else None,d['pattern'])
                       ==(d['stdout'].encode(),d['status']) for d in demos):matched.append(spec)
            report[mode][label]=dict(checked=count,matched=matched)
    save('pipes-frozen.json',report)
    with TemporaryDirectory() as tmp:
        for mode in MODES:
            scored={spec:0 for spec in report[mode]['adapters']['matched']}
            if scored:
                for _,_,data,pat in tests():
                    expected=utility(put(Path(tmp),data),pat,mode)
                    for spec in scored:scored[spec]+=int(pipeline(src,spec,data,pat)==expected)
            report[mode]['held_out']=[dict(program=k,correct=v) for k,v in scored.items()]
            print(mode,report[mode])
    save('pipes.json',report)

if __name__=='__main__':main()
