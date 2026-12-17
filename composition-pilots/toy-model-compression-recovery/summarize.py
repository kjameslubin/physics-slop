"""Validate all test counts and report means. Run after recover.py for all seeds."""
from pathlib import Path
from statistics import mean
import csv
root=Path(__file__).resolve().parent
seeds=(17,29,43)
def read(path):
    with path.open() as f:
        return list(csv.DictReader(f))
rows=[]
for seed in seeds:
    folder=root/'results'/f'seed-{seed}'
    group=read(folder/'scores.csv')
    assert len(group)==24
    for r in group:
        assert int(r['seed'])==seed
        assert int(r['correct'])*100/262144==float(r['accuracy_pct'])
        name=f"{r['method']}-{r['training']}-{r['width']}.bin"
        assert int(r['weight_bytes'])==(folder/name).stat().st_size==4*(544+225*int(r['width']))
    rows.extend(group)
old=read(root.parent/'toy-model-compression-training'/'results'/'summary.csv')
methods={'uniform4':'int4','table4':'aware_table4','expanded':'pruned','pruned':'pruned'}
table=[]
for sample in ('original','fresh'):
    for method,prior in methods.items():
        for source in ('none','same','new'):
            group=[r for r in rows if (r['sample'],r['method'],r['training'])==(sample,method,source)]
            assert sorted(int(r['seed']) for r in group)==list(seeds)
            acc=[float(r['accuracy_pct']) for r in group]
            bpc=mean(float(r['bits_per_char']) for r in group)
            if source=='none':
                saved=next(r for r in old if r['sample']==sample and r['method']==prior and int(r['width'])==(128 if prior=='pruned' else 256))
                assert abs(mean(acc)-float(saved['accuracy']))<1e-8
                assert abs(bpc-float(saved['bpc']))<1e-6
            table.append(dict(sample=sample,method=method,training=source,mean_pct=mean(acc),min_pct=min(acc),max_pct=max(acc),mean_bits_per_char=bpc))
            print(sample,method,source,f'{mean(acc):.4f}',f'{bpc:.5f}')
with (root/'results'/'summary.csv').open('w',newline='') as f:
    out=csv.DictWriter(f,fieldnames=table[0].keys())
    out.writeheader()
    out.writerows(table)
