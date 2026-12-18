from search import learn,ROOT,batch,Teacher
from basis import OPS,CURSOR
import json
if __name__=='__main__':
    rows,qs=batch('fit',721)
    teacher=Teacher(rows)
    for label,ops,depth in [('no_memory',tuple(o for o in OPS if o not in ('mask','save')),14),('cursor',CURSOR,20)]:
        result=learn(rows,qs,teacher,False,ops,depth)
        print('total',label,result['proposals'],result['fit_ms'],flush=True)
        (ROOT/(label+'.json')).write_text(json.dumps(result,indent=2)+'\n')
