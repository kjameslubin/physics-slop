from beam import *
import tempfile
G=('f14','f15')
def dev(mode,groups=G):
    pp=policy(groups,mode)
    for txt in (False,True):
        with tempfile.TemporaryDirectory() as tmp:
            data=vm.fixture(Path(tmp),643117,False,txt)
            ds={k:[a[0] for a in v] for k,v in data.items()}
            for task in vm.TASKS:
                if (task=='lines')!=txt:continue
                ys=[vm.goal(a,task) for a in data['ordinary']]
                r=solve(pp,ds['ordinary'],ys,ds['witness'],192,24000,16,12,pp.net is not None,mode in ('both','progress','recent_progress'))
                p=vm.planned(pp,r,ds['query'])
                vm.grade(r,p,[vm.goal(a,task)[1] for a in data['query']],ds['test'],[vm.goal(a,task)[1] for a in data['test']])
                w=r['winner']
                print(mode,task,r['success'],len(p),round(r['elapsed_ms']),[(f['at'],f['code'],f['matches']) for f in r['fits'][:2]],flush=True)
if __name__=='__main__':dev(sys.argv[1])
