"""Explore longer edits on the training problems only. Same objective."""
from discover import *
import edits
def run(job):
    row,methods=job
    seed,flip,s=row['seed'],row['flip'],row['scope']
    ps=[vm.compile_words(PAIR,x) for x in row['search']['programs']]
    edits.DEPTH=8
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp);d=q.demo(root/'demo',seed,0,flip)[0]
        result={}
        for mode in methods:
            nd,pred,info=plan(root/mode,d,ps,seed*100+int(s=='config'),mode)
            world=project_row(nd)
            answers={k:q.label(world,s,k) for k in q.TASKS}
            choices={k:select(pred,g) for k,g in answers.items()}
            passed=[k for k,j in choices.items() if j in row['valid'][k]]
            result[mode]=dict(info=info,answers=answers,choices=choices,pred=pred,passed=passed,
                              separates=len(set(answers.values())))
        row['arms']=result
        return row
if __name__=='__main__':
    rows=read('discovery.json')['rows']
    with ProcessPoolExecutor(max_workers=4) as pool:
        deep=list(pool.map(run,[(v,('active','random')) for v in rows]))
        report('deep.json',deep)
        learn(deep,pool,'deep-memory.json')
