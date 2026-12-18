"""Only this layer and the evaluator can access reference paths."""
from common import *
import random,tempfile
KNOWN={name:'notes' if name=='lines' else 'tree' for name in vm.TASKS}
VALID={'miss':'tree','root_dirs':'tree','last_path_name':'tree','selected':'notes',
       'local_dirs':'local','local_reverse':'local','local_total':'local','local_stems':'local',
       'log_total':'file','log_reverse':'file','log_first':'file','log_lower':'file'}
NEW={'folded_names':'tree','root_total':'tree','directory_names':'tree','first_hit':'tree',
     'miss_lines':'notes','last_line':'notes',
     'immediate_names':'local','local_folded_count':'local','local_last_name':'local',
     'log_different':'file','log_sorted':'file','log_last_upper':'file'}

def make(root,seed,flip,kind,part,i,stress=False,known=False):
    if kind in ('tree','notes'):
        d,path,ext=vm.extra(root,seed,flip,part,i,kind=='notes')
        if part=='query' and i==0 and kind=='tree':
            vm.emit(path/'aaa'/('zulu'+ext))
            vm.emit(path/'zzz'/('alpha'+ext))
        if kind=='tree' and stress:
            for f in ('aaa/zulu'+ext,'zzz/alpha'+ext,'.secret'+ext,'temp'+ext+'.old','Cap'+ext.upper()):
                vm.emit(path/f)
            (path/'empty').mkdir()
        elif kind=='notes':
            if not known:
                lines=['No','PRE'+ext,'x'+ext+'z',ext.upper(),'No','  left'+ext,'  two '+ext+' '+ext]*2
                random.Random(seed+i).shuffle(lines)
                vm.emit(path,'\n'.join(lines[:5+i%9])+'\n')
            if stress:
                vm.emit(path,path.read_text()+'plain\nprefix'+ext+'suffix\n'+ext.upper()+'\n  left'+ext+'\ntrailing '+ext+' '+ext+'\n')
        return d,path,ext
    root.mkdir()
    rng=random.Random(seed*1000+i+('ordinary','witness','query','test').index(part)*100)
    name='item '+str(rng.randrange(10000))
    path=root/name
    if kind=='local':
        ext=rng.choice(['.py','.js','.md'] if part!='test' else ['.lua','.rb','.rs'])
        for k in range(i%3+1):
            folder=path/('dir'+str(k))
            for j in range(1+rng.randrange(3)):
                vm.emit(folder/(str(j)+ext))
            vm.emit(folder/('x'+ext+'.bak'))
        for j in range(1+rng.randrange(4)):
            vm.emit(path/('A'+str(j)+ext))
        vm.emit(path/('X'+ext.upper()))
        vm.emit(path/'read me')
        vm.emit(path/('dot'+ext)/'unrelated')
        if stress:
            vm.emit(path/('aaa'+ext)/('Space '+ext))
            vm.emit(path/('zZz'+ext))
            vm.emit(path/('dot'+ext+'.bak'))
            vm.emit(path/'d'/'deep'/('A0'+ext))
    else:
        ext=rng.choice(['mu','op','net'] if part!='test' else ['Kx','si','a2'])
        line=['begin '+ext,ext+' again','  '+ext,'note','x'+ext+'x',ext.upper(),ext+' '+ext,'no','end']
        rows=[rng.choice(line) for k in range(4+rng.randrange(9))]+[ext]
        rng.shuffle(rows)
        if stress:rows=['',' '+ext+'  ']+rows+['a'+ext+'b',ext+' '+ext,'STOP']
        vm.emit(path,'\n'.join(rows)+('' if i%2 else '\n'))
    vm.emit(root/'noise'/'other','out of scope\n')
    return vm.Disk(root,(ext,name) if flip else (name,ext),()),path,ext

def reference(row,task):
    if task in KNOWN:return vm.goal(row,task)
    _,p,x=row
    if p.is_file():
        lines=p.read_text().splitlines()
        selected=[s for s in lines if x in s]
        if task=='selected':return 'SS',tuple(selected)
        if task=='log_total':return 'I',len(selected)
        if task=='log_reverse':return 'SS',tuple(reversed(selected))
        if task=='log_first':return 'S',selected[0]
        if task=='log_lower':return 'SS',tuple(s.lower() for s in selected)
        if task=='miss_lines':return 'I',len(lines)-len(selected)
        if task=='last_line':return 'S',lines[-1]
        if task=='log_different':return 'I',len(set(selected))
        if task=='log_sorted':return 'SS',tuple(sorted(selected))
        if task=='log_last_upper':return 'S',selected[-1].upper()
    else:
        files=[v for v in sorted(p.rglob('*')) if v.is_file()]
        hit=[v for v in files if v.name.endswith(x)]
        direct=[v for v in files if v.parent==p]
        if task=='miss':return 'I',len(files)-len(hit)
        if task in ('root_dirs','local_dirs'):return 'I',sum(v.is_dir() for v in p.iterdir())
        if task=='last_path_name':return 'S',files[-1].name
        if task=='local_reverse':return 'SS',tuple(v.name for v in reversed(hit))
        if task=='local_total':return 'I',len(files)
        if task=='local_stems':return 'SS',tuple(sorted(set(v.name for v in hit)))
        if task=='folded_names':return 'SS',tuple(sorted(v.name.lower() for v in hit))
        if task=='root_total':return 'I',len(direct)
        if task=='directory_names':return 'SS',tuple(sorted(v.name for v in p.iterdir() if v.is_dir()))
        if task=='first_hit':return 'S',hit[0].name
        if task=='immediate_names':return 'SS',tuple(sorted(v.name for v in direct))
        if task=='local_folded_count':return 'I',sum(v.name.lower().endswith(x) for v in files)
        if task=='local_last_name':return 'S',hit[-1].name
    raise ValueError(task)

def cases(root,seed,flip,kind,known,limit):
    def rows(part,n,shift=0,stress=False):
        return [make(root/(part+str(shift)+'_'+str(i)),seed+shift,flip,kind,part,i,stress,known) for i in range(n)]
    return (rows('ordinary',6),rows('witness',2),rows('query',16),
            rows('test',limit,81031)+rows('test',limit,223421,True))
