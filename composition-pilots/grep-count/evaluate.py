"""Score the frozen policies on unseen one-file tasks. No search is performed here."""
from collections import Counter,defaultdict
from tempfile import TemporaryDirectory
import csv
import hashlib
import json
import random
import subprocess
from cases import MODES, TRAIN, put, utility, get_path, Path
from engine import ROOT, PRIOR, SOURCES, execute, read_source
from episodes import MODULES
from train import save, CONDITIONS

MODULE_NAMES='base64 bdb bisect bz2 cmd codecs codeop colorsys configparser dis enum filecmp fileinput gzip hashlib inspect ipaddress linecache mimetypes pickle pprint queue selectors zipimport'.split()
assert not set(MODULE_NAMES)&set(sum(MODULES.values(),[]))
PATS=['def ', 'return', '#', 'NOMATCH-937841', '^class ', '^$', '[0-9]', 'a.b']
CHECKS=[(b'', 'x'),(b'xxxx', 'x'), (b'x x x\nxx\n', 'x'),
        (b'\n\n\n', ''),(b'x\n\n', '^$'),(b'x.\nxyz\n', '.'),
        (b'\t\tab\nx\t\n','\t'),(b'-a\n-b\n-a','-a'),(b'x\nx\nx','x'),
        (b'12\n\n34\n', '[0-9]'), (b'ABC\nab\nA','^A'),(b'aaa\nbaa\naa\n','aa'),
        (b't\nend\nend','end$'),(b'miss\n', 'abc'),(b'ax\nxxx!\n','x'),
        (b'no\nwhy?\n', 'o$'),(b'x\n\n\nx\n', '^x$'),(b'xyxyxy\n\n','xy'),
        (b'\n\n---\n','-'),('café\nβ\ncafé'.encode(),'café'),
        (b'line\r\nnext\n','e$'),(b'.a\n.\na\n','.'),(b'xx\nxx\n', '^a'),
        (b'xx\n^a\n', '^a')]
def tests():
    for name in MODULE_NAMES:
        data=(Path(get_path('stdlib'))/(name+'.py')).read_bytes()
        assert b'\0' not in data
        for pat in PATS:yield 'module',name,data,pat
    for i,(data,pat) in enumerate(CHECKS):yield 'edge',str(i),data,pat
    rng=random.Random(931131)
    for i in range(144):
        items=[''.join(rng.choices('xyza^.1 -',k=rng.randrange(0,40))) for _ in range(1+i%17)]
        data=('\n'.join(items)+('\n' if i%2==0 else '')).encode()
        pat=['x','a','z','xy','.', '^a', 'z$', '^[xy]', 'a.*z', '[0-9]', '^$', ''][i%12]
        yield 'generated',str(i),data,pat
    for i,pat in enumerate(PATS):yield 'missing',str(i),None,pat

def native_wc(root,content):
    r=subprocess.run(['wc','-l'],cwd=root,env={'LC_ALL':'C','PATH':'/usr/bin:/bin'},
                     input=content,capture_output=True,check=True)
    return r.stdout.strip()+b'\n',r.returncode

def controls(root,src,path,pat,mode,cache):
    if not cache:
        (body,rc),_,_=execute(src['grep'],pat,path=path)
        (count,code),_,_=execute(src['wc'],'',data=body)
        cache['frozen_pipe']=(count,code)
        cache['frozen_status']=(count if rc!=2 else b'',rc)
        lf=body+(b'\n' if body and not body.endswith(b'\n') else b'')
        cache['frozen_repaired']=(execute(src['wc'],'',data=lf)[0][0] if rc!=2 else b'',rc)
    body,rc=utility(path,pat,mode,False)
    count,code=native_wc(root,body)
    return {**cache,'native_pipe':(count,code),'native_status':(count if rc!=2 else b'',rc)}

def main():
    prior,digest=read_source()
    policies=[]
    groups={}
    for label,prefix in [('six',''),('seven','extra-')]:
        bundle=json.loads((ROOT/(prefix+'frozen.json')).read_text())
        assert digest==bundle['weights_sha256']
        for row in csv.DictReader((ROOT/(prefix+'search.csv')).open()):
            key=(label,row['goal'],row['order'],row['arm'])
            p=bundle['policies'][int(row['policy'])]
            if p not in policies:policies.append(p)
            groups.setdefault(key,Counter())[policies.index(p)]+=1
    # Group identical policies so each needs just one execution per case.
    which={mode:sorted({p for key,counts in groups.items() if key[1]==mode for p in counts}) for mode in MODES}
    questions=json.loads((ROOT/'probes.json').read_text())
    seen=set()
    excluded={(data,pat) for data,pat in TRAIN}
    for m in MODES:
        for r in questions[m]['questions']:excluded.add((r['data'].encode(),r['pattern']))
    hits=defaultdict(Counter)
    totals=Counter()
    fail={}
    examples=[]
    manifest=[]
    with TemporaryDirectory() as tmp:
        root=Path(tmp)
        for group,name,data,pat in tests():
            assert (data,pat) not in excluded and (data,pat) not in seen
            seen.add((data,pat))
            path=put(root,data)
            totals[group]+=1
            totals['all']+=1
            manifest.append(dict(kind=group,name=name,pattern=pat,
                      sha256=hashlib.sha256(data).hexdigest() if data!=None else None))
            cache={}
            for mode in MODES:
                want=utility(path,pat,mode)
                results={str(j):execute(policies[j],pat,path=path)[0] for j in which[mode]}
                results.update(controls(root,prior,path,pat,mode,cache))
                for key,pred in results.items():
                    if want==pred:
                        hits[mode,key]['all']+=1
                        hits[mode,key][group]+=1
                    else:
                        fail.setdefault(mode+'-'+key,dict(kind=group,name=name,pat=pat,
                            predicted=[pred[0].decode(),pred[1]],actual=[want[0].decode(),want[1]]))
                if group=='edge' and int(name) in (0,1,5,8,16,23):
                    examples.append(dict(mode=mode,data=data.decode(),pat=pat,stdout=want[0].decode(),
                                         code=want[1],results={k:[v[0].decode(),v[1]] for k,v in results.items()}))
    summary={}
    for (label,mode,condition,arm),counts in groups.items():
        n=sum(counts.values())
        mean=sum(hits[mode,str(i)]['all']*c for i,c in counts.items())/n
        perfect=sum(c for i,c in counts.items() if hits[mode,str(i)]['all']==totals['all'])
        summary.setdefault(label,{}).setdefault(mode,{}).setdefault(condition,{})[arm]=dict(
            mean_exact=mean,perfect=perfect,trials=n,percent=100*mean/totals['all'],policy_counts=counts)
    result=dict(totals=totals,policies=policies,hits={m:{k:v for (mode,k),v in hits.items() if mode==m} for m in MODES},
                summary=summary,failures=fail,examples=examples)
    save('cases.json',manifest)
    save('scores.json',result)
    print(totals,'distinct input and pattern pairs')
    for m in MODES:
        print(m,[(k,v['all']) for k,v in result['hits'][m].items()])
        for label in summary:
            print(label,m,{a:(round(r['percent'],2),r['perfect']) for a,r in summary[label][m]['uniform'].items()})

if __name__=='__main__':main()
