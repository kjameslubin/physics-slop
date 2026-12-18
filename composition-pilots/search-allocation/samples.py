"""Replay selected frozen searches and render their observations. No fitting."""
from final import *
from pathlib import Path

def inspect_values(r,d):
    state=('P',d.start,d.start)
    trace=[]
    for a in vm.compile_words(PAIR,r['raw']):
        state=vm.step(d,state,a)
        typ,val,wd=state
        fmt=lambda p:'/'.join(p) or '.'
        if typ=='P':s=fmt(val)
        elif typ=='PP':s=str(len(val))+' paths'
        elif typ=='SS':s=str(len(val))+' names'
        else:s=repr(val)
        trace.append(f'{a[2]:25} {s:30}  {fmt(wd)}')
        if typ=='SS':trace.append(' '*26+' | '.join(val))
    return trace,state[:2]
def main():
    seal()
    seed=DRAW[0]
    book=read('replication.json')['rows']
    allocate.Lane.__init__=layer.init
    allocate.Lane.collect=layer.observe
    weights=read('model.json')['weights']
    out=['# Four search traces','',f'Seed {seed}, marker in slot 0. All four runs use exactly the same six input trees, two unlabeled witnesses and two arguments per tree. Only the requested example outputs change. The English descriptions below are for readers. The solver receives no English task description.','',
         'The solver tries both bindings of the saved path call and pays for both. Each queue gets 32 attempts. The score uses the first 27, one complete layer. It estimates which queue will find an answer first. It stays fixed as the queues take turns. A proposal tries one instruction across the example batch. Execution of the final program is a separate operation.','',
         '## Inputs','', '| Demo | Start | Marker | Suffix | Directory reached by the path call |','|---|---|---|---|---|']
    with tempfile.TemporaryDirectory() as tmp:
        rows=[cases(Path(tmp)/str(i),seed,False,i) for i in range(56)]
        ds=[v[0] for v in rows]
        for i,(d,paths,ext) in enumerate(rows[:6],1):
            out.append(f'| {i} | `{"/".join(d.start)}` | `{d.args[0]}` | `{ext}` | `{paths["config"].relative_to(d.root)}` |')
        for name,scope,title in [('total_files','current','Count all files below the current directory'),
                                  ('total_files','config','Count all files below the configured directory'),
                                  ('sorted_distinct','config','Return sorted, distinct matching filenames'),
                                  ('directories','current','Count immediate subdirectories here')]:
            v=next(a for a in book if a['seed']==seed and not a['flip'] and a['scope']==scope and a['task']==name)
            y=[reference(x,scope,name) for x in rows]
            r=allocate.allocate(ds[:8],y[:6],'learn',weights)
            grade(r,ds[8:],y[8:])
            orig=v['runs']['learn192']
            assert all(r[k]==orig[k] for k in ('attempts','code','raw','events','lanes','costs','matches','ok'))
            assert orig['extra']==24 and r['matches']==48
            event=r['events'][0]
            first=('current','configured')[event['lead']]
            out.extend(['','## '+title,'','Six target outputs in demo order','','```text'])
            for _,val in y[:6]:out.append(' | '.join(val) if isinstance(val,tuple) else str(val))
            out.extend(['```','',f'The configured queue scored {100*event["p"]:.1f}%. The {first} queue went first after warmup.','',
                     '| Stage | Current attempts | Configured attempts | Combined with binding checks |','|---|---:|---:|---:|',
                     '| Warmup | 32 | 32 | 66 |'])
            used=[32,32]
            for ev in r['events']:
                for j in (ev['lead'],1-ev['lead']):
                    used[j]=min(ev['end'],r['lanes'][j])
                    done=used==r['lanes']
                    out.append(f'| {"Fit" if done else "Pause"} | {used[0]:,} | {used[1]:,} | {2+sum(used):,} |')
                    if done:break
            assert used==r['lanes']
            out.extend(['',f'Found `{" ".join(r["code"])}` in {r["attempts"]:,} proposals. One beam of width 384 used {v["runs"]["one384"]["attempts"]:,}. The saved answer passed 48 fresh and 24 stress cases.','',
                     'Expanded program on demo 1. The last column is the working directory.','','```text'])
            trace,z=inspect_values(r,ds[0])
            assert z==y[0]
            out.extend(trace+['```',''])
            _,z=inspect_values(r,ds[8])
            assert z==y[8]
            out.append('First unseen project, starting in `'+ '/'.join(ds[8].start)+'` with `'+ds[8].args[0]+'` and `'+ds[8].args[1]+'`. The prediction and reference agree on `'+(' | '.join(z[1]) if z[0]=='SS' else str(z[1]))+'`.')
    (HERE/'samples.md').write_text('\n'.join(out)+'\n')
if __name__=='__main__':main()
