"""Hold all trained program choices fixed. Verify startup before scoring."""
from trials import *
if __name__=='__main__':
    scope,sessions=sample(0)
    with scope as (root,g):
        check=teacher(root,g,['channel','-'])
        assert check[0].state==g.start and not check[0].ok
        assert check[1].state.here==g.start.last and check[1].ok
    for need,key in [(False,'frozen.json'),(True,'supplement.json')]:
        g,pool,path=observed_data(need)
        saved=load(key)
        for d in saved['logs']:
            obs=Observer(g);guard=d['guard']
            assert all(obs.test(guard,node)==ok for node,ok in pool)
            assert all(run(g,obs,guard,saved['policy'],s,c)==result for s,c,result in path)
        print(key,'training predictions unchanged')
    audit(collect())
