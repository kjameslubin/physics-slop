"""Post hoc tests of how much structure the curriculum supplied. No updates."""
from trial import *

REMOVALS={'omit_marker':['f10','f11'],'omit_config':['f12','f13'],'omit_suffix':['f8','f9'],
          'omit_all':['f8','f9','f10','f11','f12','f13'],'raw_large':[]}

def check(seed,flip):
    with tempfile.TemporaryDirectory() as t:
        root=Path(t)
        d,_=make_bank(root,seed,flip,'ordinary',6)
        y=[answer(v,'project',flip) for v in d]
        w,_=make_bank(root,seed,flip,'witness',2)
        guards,_=make_bank(root,seed,flip,'test',24)
        truth=read(f'trial-{seed}-{int(flip)}.json')['verification']
        result={}
        for name,prune in REMOVALS.items():
            pp=load_policy(bool(prune))
            # Keep all IDs and the original fitted output weights. Mask calls
            # only at inference. Do not renumber the remaining symbols.
            pp.lib['P']=[op for op in pp.lib['P'] if op[2] not in prune]
            width,cap=(192,24000) if prune else (512,240000)
            r=solve(pp,d,y,w,width,cap,16,12,True)
            valid=[]
            for j,f in enumerate(r['fits']):
                program=compile_words(pp.lib,f['code'])
                if [output(z,program) for z in guards]==truth:valid.append(j)
            r['valid']=valid
            result[name]=r
        return result

if __name__=='__main__':
    seal()
    out={}
    for seed in SEEDS:
        for flip in (False,True):
            r=check(seed,flip)
            print(seed,flip,{k:(v['attempts'],len(v['layers']),v['valid']) for k,v in r.items()},flush=True)
            out[f'{seed}-{int(flip)}']=r
    write('controls.json',out)
