"""Two tiny examples for checking the handling of the first and last record."""
from replay import OUT
from final import test_tasks,SEEDS
from suites import unix,oracle
from solve import run,load
import json
args=(b'ax',b'by',b'cz')
cases=(((b'ax by cz\n',),args),((b'ax by cz\n',b'ink gray\n',b'ax by cz end\n'),args))
def main():
    tasks=test_tasks()
    answers=[tuple(unix(c,t.code) for c in cases) for t in tasks]
    assert all(want==tuple(oracle(*c,t.code) for c in cases) for want,t in zip(answers,tasks))
    result={}
    for seed in SEEDS:
        converted=load(f'test-{seed}.json')
        for name in ('calls','probe'):
            a=json.loads((OUT/f'{name}.json').read_text())
            if name=='calls':
                for k,v in a['orders'][str(seed)].items():converted['calls_'+k]=v['tasks']
            else:
                for k,v in a[str(seed)].items():
                    for typ,r in v.items():converted['probe_'+k+'_'+typ]=r['fits']
        record=result[seed]={}
        for arm,rows in converted.items():
            fails=[]
            for i,r in enumerate(rows):
                if not r['valid']:continue
                pred=run(cases,r['program'])
                if pred!=answers[i]:
                    fails.append(dict(task=i,program=r['program'],goal=list(tasks[i].code),expected=[x.decode() for x in answers[i]],observed=[x.decode() for x in pred]))
            record[arm]=dict(previous=sum(x['valid'] for x in rows),failed=fails)
            if arm in ('blend_mined','blend_base','probe_blend_mined_contrast','probe_blend_mined_random'):
                print(seed,arm,record[arm])
        print('failed task IDs',sorted({f['task'] for d in record.values() for f in d['failed']}))
    (OUT/'edge.json').write_text(json.dumps(result,indent=2)+'\n')
if __name__=='__main__':main()
