"""Additional timing checks with the identical three-arm driver."""
from recount import *
def main():
    details=read(D/'scores.csv')
    output=[]
    same={(x['group'],int(x['seed']),x['arm'],int(x['i'])):x for x in details}
    with tempfile.TemporaryDirectory() as td:
        exe=Path(td)/'solver'
        out=Path(td)/'timings.csv'
        ns={'__file__':str(D/'build.py')}
        exec((D/'build.py').read_text().split('body=(D/')[0],ns)
        body=(D/'driver.cpp').read_text()
        for mode in ('original','pruned','freeze'):
            raw=(BASE/'search.cpp').read_text().split('int main(')[0] if mode=='original' else ns['raw']
            driver=body if mode!='freeze' else body.replace('&& family>=3)layout.observe','&& family>=3 && layout.winner<0)layout.observe')
            subprocess.run(['clang++','-std=c++17','-O3','-ffp-contract=off','-x','c++','-','-o',str(exe)],input=raw+ns['layout']+driver,text=True,check=True)
            for g in ('layout','fresh'):
                binary=(D if g=='fresh' else BASE)/(g+'.bin')
                subprocess.run([str(exe),str(binary),str(out)],check=True)
                for s,m,run in collapse(read(out),g):
                    seed=SEEDS[s]+(240000 if g=='fresh' else 0)
                    arm=['plain','open','layout'][m]
                    for r in run:
                        a=same[g,seed,arm,int(r['i'])]
                        assert a['program']==r['result']
                        if mode!='original':assert r['steps']==a['steps']
                        assert r['after']==a['after']
                    for kind in ('all','insert','weave','later','random'):
                        rows=[r for r in run if kind=='all' or same[g,seed,arm,int(r['i'])]['kind']==kind or (kind=='later' and int(same[g,seed,arm,int(r['i'])]['rank'])>4)]
                        output.append(dict(variant=mode,group=g,arm=arm,seed=seed,kind=kind,n=len(rows),ms=sum(int(r['ns']) for r in rows)/1e6,steps=sum(int(r['steps']) for r in rows)))
                print(mode,g,flush=True)
    write(D/'controls.csv',output)
    for m in ['original','pruned','freeze']:
        for g in ['layout','fresh']:
            for k in ['all','weave','later','insert']:
                val=[sum(r['ms'] for r in output if r['variant']==m and r['group']==g and r['arm']==a and r['kind']==k) for a in ['plain','open','layout']]
                print(m,g,k,*[round(x,3) for x in val])
if __name__=='__main__':main()
