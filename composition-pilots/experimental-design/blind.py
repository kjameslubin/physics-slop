"""Expected performance of a same-length random edit sequence. Exploratory."""
from confirm_edits import *
from bank import newbank
def blind(v):
    fam=v['family']
    n=len(v['arms']['typed']['info']['actions'])
    sequences=newbank(4412981,[n]*16)
    progs=[vm.compile_words(PAIR,words) for words in v['search']['programs']]
    with tempfile.TemporaryDirectory() as tmp:
        d=fixture(Path(tmp)/'d',v['seed'],0,v['flip'],fam)[0]
        where=focus(d,progs)
        results=[]
        for i,seq in enumerate(sequences):
            nd=mutate(Path(tmp)/str(i),d,where,seq)
            pred=tuple(predict(nd,p) for p in progs)
            results.append(sum(select(pred,target(project_row(nd),v['scope'],k)) in valid for k,valid in v['valid'].items()))
        return results
if __name__=='__main__':
    lock()
    book={}
    with ProcessPoolExecutor(max_workers=4) as pool:
        for family in TASKS:
            scores=list(pool.map(blind,read('fresh-'+family+'.json')['rows']))
            counts=list(map(sum,zip(*scores)))
            book[family]=counts
            print(family,sum(counts)/len(counts),max(counts),counts,flush=True)
    dump('blind.json',book)
