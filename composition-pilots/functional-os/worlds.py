"""Fixture and reference code. Only local, disposable files; no symlinks."""
from language import *
import subprocess

def emit(path,v='data\n'):
    path.parent.mkdir(exist_ok=True,parents=True)
    path.write_text(v)

def project(root,seed,depth=2,levels=2,edge=True,outer=True,flip=False,flat=False):
    rng=random.Random(seed)
    root.mkdir()
    marker=rng.choice(['project.cfg','.source','build.map','root.txt'])
    ext=rng.choice(['.py','.md','.c','.js'])
    base=root/'work'/('p'+str(seed%31))
    start=base.joinpath(*['sub'+str(i) for i in range(depth)])
    start.mkdir(parents=True)
    source=rng.choice(['assets','src dir','gen/area','code','pkg/lib'])
    emit(base/marker,source+'\n')
    if outer:
        emit(root/marker,'outer\n')
        emit(root/'outer'/('mismatch'+ext))
    emit(base/'readme.txt')
    emit(base/('outside'+ext))
    if depth>0:emit(start/'local'/('outside'+ext))
    target=base/source;target.mkdir(parents=True,exist_ok=True)
    for level in range(levels+1):
        path=target.joinpath(*['branch'+str(i) for i in range(level)])
        path.mkdir(parents=True,exist_ok=True)
        n=rng.randrange(1,5) if not flat else 1
        for j in range(n):emit(path/('item '+str(j)+ext))
        if edge:
            emit(path/('miss'+ext+'.old'))
            emit(path/('upper'+ext.upper()))
            emit(path/'.hidden.dat')
            (path/('folder'+ext)).mkdir()
            emit(path/('folder'+ext)/('extra'+ext))
            if level==0:emit(path/'parallel'/('item 0'+ext))
    args=(ext,marker) if flip else (marker,ext)
    return Disk(root,args,start.relative_to(root).parts)

def lesson(root,name,j,seed):
    if name in ('localname','ascend'):
        d=project(root,seed,0 if name=='localname' else [0,1,3,2,4,1,3,4][j%8],j%3,True,True)
        if j%2:
            emit(root.joinpath(*d.start)/'other'/'nested'/'d'/'x'/'unused')
        return d
    d=project(root,seed,0,1+j%4,True,False)
    base=root.joinpath(*d.start)
    # Different folder names and contents in every lesson.
    name1='d '+str(j)
    word=['.js','.md','.c','.py'][j%4]
    sub=base/name1
    sub.mkdir()
    emit(sub/'inside',str(j))
    emit(base/('loose'+word))
    emit(base/'samples'/('second'+word))
    emit(base/'samples'/('backup'+word+'.old'))
    emit(base/'samples'/('folder'+word)/'log')
    text=['one','green','part','or','red','one','two','blue'][j%8]
    doc='log'+str(j)
    emit(base/doc,'\n'.join(['start '+text,'other',text+' and '+text,
         'x'+text+'x','tail',text.upper()]+[text]*j+['missing','']*(j%4))+'\n')
    if name=='enter':d.args=(name1,word)
    elif name in ('linefilter','linecount'):d.args=(doc,text)
    else:d.args=('samples',word)
    return d

def answer(d,name,flip=False,external=False):
    home=d.root.joinpath(*d.start)
    a,b=d.args[::-1] if flip else d.args
    as_path=lambda p:p.relative_to(d.root).parts
    def sh(where,*cmd):
        p=subprocess.run(cmd,cwd=where,env={'PATH':'/usr/bin:/bin','LC_ALL':'C'},
                         capture_output=True,check=True)
        return p.stdout.decode().splitlines()
    if name=='enter':
        dest=home/a
        return ('P',as_path(dest),as_path(dest))
    if name=='listing':return 'SS',tuple(sorted(v.name for v in home.iterdir()))
    if name in ('linefilter','linecount'):
        rows=tuple(v for v in (home/a).read_text().splitlines() if b in v)
        return ('SS',rows) if name=='linefilter' else ('I',len(rows))
    if name=='ascend' or name=='project':
        while not (home/a).is_file():
            if home==d.root:return None
            home=home.parent
        if name=='ascend':return 'P',as_path(home),as_path(home)
    if name in ('localname','project'):
        home=home/(home/a).read_text().strip()
        if name=='localname':return 'P',as_path(home)
    if name in ('allfiles','suffixfiles','project'):
        paths=tuple(sorted(as_path(v) for v in home.rglob('*') if v.is_file()
                        and (name=='allfiles' or v.name.endswith(b))))
        if external:
            cmd=['find','.','-type','f']
            if name!='allfiles':cmd+=['-name','*'+b]
            result=sh(home,*cmd)
            assert paths==tuple(sorted(as_path(home/v) for v in result))
        return ('I',len(paths)) if name=='project' else ('PP',paths)
    raise ValueError(name)

def shell_count(d,flip=False):
    marker,ext=d.args[::-1] if flip else d.args
    # All inputs are generated fixture data passed as positional arguments.
    script='''set -eu
while [ ! -f "$1" ]; do
  [ "$PWD" != "$3" ] || exit 6
  cd ..
done
src=$(cat "./$1")
cd "./$src"
find . -type f -name "*$2"
'''
    r=subprocess.run(['/bin/sh','-c',script,'oracle',marker,ext,str(d.root.resolve())],
           cwd=d.root.joinpath(*d.start),env={'PATH':'/usr/bin:/bin','LC_ALL':'C'},
           capture_output=True,check=True)
    return ('I',len(r.stdout.splitlines()))
