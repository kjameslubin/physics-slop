"""Check source hashes, charges, label provenance and stability of the learned comparisons."""
from induce import *
from contextlib import redirect_stdout
from io import StringIO
def main():
    rep=read('replay')
    for field in ('inputs','matched','locked'):
        for p,h in rep[field].items():assert hashlib.sha256((SRC/p).read_bytes()).hexdigest()==h,p
    training=read('training');report={}
    for group,training_group in training['data'].items():
        examples=training_group['records']
        assert len(examples)==24 and all(v['run']['ok'] for v in examples)
        for name,pool in [('scalar',SCALAR),('lists',RICH)]:
            tag=group+'_'+name
            with redirect_stdout(StringIO()):
                chosen=choose(examples,pool)
                assert [e.string(v) for v in chosen]==[e.string(v) for v in training['models'][tag]]
                omit={seed:[e.string(r) for r in choose([v for v in examples if v['seed']!=seed],pool)] for seed in fit.TRAIN_SEEDS}
            report[tag]=dict(chosen=[e.string(v) for v in chosen],omit_one_seed=omit)
    summary={}
    for tag in ('standard','balanced','heldout_standard','heldout_balanced','distractors'):
        d=read(tag)
        assert totals(d['rows'])==(d['summary'] if tag=='distractors' else d['summary']['all'])
        for v in d['rows']:
            for arm,r in v['runs'].items():
                assert r['attempts']==40+sum(n for j,n in r['stages'])<=24000
                assert (r['matches']==24)==r['ok']
                assert r['charge']==(r['attempts'] if r['ok'] else 24000)
                if r['ok']:assert v['idx']==r['winner']
            if tag.startswith('heldout'):
                a,b=v['runs']['bag'],v['runs']['balanced_lists']
                assert all(a[k]==b[k] for k in ('scores','order','attempts','code','costs','winner','matches'))
        summary[tag]=totals(d['rows'])
    questions=read('questions')
    for v in questions['records']:
        assert len(v['winning_programs'])==5
        assert v['choices']['active']==v['splits'][:12].index(max(v['splits'][:12]))
        assert v['max_possible']==max(v['answers_per_tree'][:12])
        assert v['choices']['replace_one']==13 and len(v['passed']['replace_one'])==5
    out=dict(rules=report,totals=summary,questions=questions['totals'])
    save('accounting',out)
    print('All review checks passed')
if __name__=='__main__':main()
