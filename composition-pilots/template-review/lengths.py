from run import *
from layouts import flip
from itertools import combinations
def variants(seed,n):
    rows,m,left,right=layout_cases(seed)
    if n==3:return rows,m+str(left)+str(right)
    g=np.random.default_rng([987001,seed,n])
    options=[]
    for x in range(7):
        other=[j for j in range(7) if j!=x]
        for take in combinations(other,n):
            q=''.join('X' if j==x else 'A' if j in take else 'B' for j in range(7))
            s=q.replace('X','')
            if sum(a!=b for a,b in zip(s,s[1:]))>=2:options.append(q)
    mask=options[int(g.integers(len(options)))]
    i=int(g.integers(7-n));j=int(g.integers(n+1))
    bank={}
    for _,p,k,pos,_,_ in rows[:64]:
        if 0<=k<8:
            b=p[:pos]+p[pos+1:]
            bank[k]=flip(b,b[0]%2)
    taken={r[1] for r in rows if r[0]!='weave'}
    for index,row in enumerate(rows):
        if row[0]!='weave':continue
        kind,_,a,b,_,rate=row
        for _ in range(200):
            u=iter(flip(bank[a][i:i+n],int(g.integers(2))))
            v=iter(flip(bank[b][j:j+6-n],int(g.integers(2))))
            fill=int(g.integers(6))
            p=tuple(next(u) if c=='A' else next(v) if c=='B' else fill for c in mask)
            if p not in taken:break
        assert p not in taken
        taken.add(p)
        rows[index]=(kind,p,a,b,fill,rate)
    assert len(taken)==256
    return rows,mask+str(i)+str(j)
def run_lengths():
    build=(D/'build.py').read_text().split("body=(D/")[0]
    ns={'__file__':str(D/'build.py')}
    exec(build,ns)
    main=(D/'driver.cpp').read_text()
    main=main.replace('argc!=3','argc!=4').replace('idx<3','idx<4').replace('?2-idx','?3-idx')
    main=main.replace('layout.winner','layout.best').replace('Arrangement layout','Flexible layout').replace('method==2 &&','method>=2 &&')
    main=main.replace('if(method==2)layout.init(past);','if(method>=2)layout.init(past,method==2?stoi(argv[3]):0);')
    files=[D/s for s in ['build.py','driver.cpp','run.py','lengths.cpp','lengths.py','lengths.md']]+[BASE/s for s in ['search.cpp','layouts.py','cases.py']]
    with tempfile.TemporaryDirectory() as td:
        exe=Path(td)/'lengths'
        subprocess.run(['clang++','-std=c++17','-O3','-ffp-contract=off','-x','c++','-','-o',str(exe)],
            input=ns['raw']+(D/'lengths.cpp').read_text()+main,text=True,check=True)
        for n in [3,2,1]:
            binary=Path(td)/'stream.bin'
            with binary.open('wb') as f:
                for s in SEEDS:
                    seed=s+410000
                    for i,(_,p,*_) in enumerate(variants(seed,n)[0]):
                        x=inputs(seed+OFFSET,i)
                        np.c_[x,answer(p,x)].astype('<i4').tofile(f)
            out=D/f'length-{n}-runs.csv'
            subprocess.run([str(exe),str(binary),str(out),str(n)],check=True)
            print(n,hashlib.sha256(binary.read_bytes()).hexdigest(),flush=True)
            files.append(out)
        save(D/'lengths.sha256',files)
if __name__=='__main__':run_lengths()
