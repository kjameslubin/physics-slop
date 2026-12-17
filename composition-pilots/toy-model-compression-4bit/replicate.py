from fit import one, training_data, HERE, e, np, r, sha, Path, argparse
from evaluate import read, evaluate, compare, json
NEW=(59,71,83,97,109,127)

def run(seed,root):
    train=training_data()
    records=[one(train,seed,d,root) for d in [0,3]]
    e.write_csv(root/f'seed-{seed}'/'runs.csv',records)

def assess(root):
    rng=np.random.default_rng(702)
    train,seen=e.windows(e.DEFAULT_DATA/e.FILES[0],e.NTRAIN,rng,set())
    meta=json.loads((root/'tests.json').read_text())
    for label in ('original','fresh','third','fourth','fifth'):
        test,stories=e.windows(e.DEFAULT_DATA/e.FILES[1],e.NTEST,rng,seen)
        assert seen.isdisjoint(stories)
        seen.update(stories)
        if label!='fifth':
            assert sha(test)==meta[label]['sha256']
    info=dict(sha256=sha(test),stories=len(stories),positions=len(test))
    (root/'replication-test.json').write_text(json.dumps(info,indent=2)+'\n')
    y=test[:,e.C]
    scores=[]
    for seed in e.SEEDS+NEW:
        folder=root/f'seed-{seed}'
        details={int(row['full_passes']):row for row in read(folder/'runs.csv')}
        estimates=[]
        for d in (0,3):
            blob=(folder/f'full-{d}.bin').read_bytes()
            assert sha(blob)==details[d]['sha256'] and len(blob)==29232
            p=r.table_decode(blob)
            guess,loss=evaluate(p,test)
            cross=e.evaluate(p,test)
            assert int(np.sum(guess==y))==cross['correct']
            assert abs(float(np.mean(loss))-cross['bits_per_char'])<1e-10
            estimates.append((guess,loss))
        (a,la),(b,lb)=estimates
        scores.append(dict(group='new' if seed in NEW else 'first',seed=seed,
                        early_pct=100*np.mean(a==y),late_pct=100*np.mean(b==y),
                        early_minus_late_pp=100*(int(np.sum(a==y))-int(np.sum(b==y)))/len(y),
                        early_bpc=la.mean(),late_bpc=lb.mean(),**compare(b,a,y)))
    e.write_csv(root/'replication.csv',scores)
    print('Fifth sample',info)
    for name,group in [('first',scores[:3]),('new',scores[3:]),('all',scores)]:
        for key in ('early_pct','late_pct','early_minus_late_pp','early_bpc','late_bpc','changed_pct'):
            x=np.array([a[key] for a in group])
            print(name,key,'mean',round(x.mean(),5),'range',round(x.min(),5),round(x.max(),5))

if __name__=='__main__':
    cli=argparse.ArgumentParser()
    cli.add_argument('--seed',type=int,choices=NEW)
    cli.add_argument('--out',type=Path,default=HERE/'results')
    args=cli.parse_args()
    if args.seed:
        run(args.seed,args.out)
    else:
        assess(args.out)
