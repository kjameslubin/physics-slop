"""Build a standalone casebook from the saved decisions. No training or resampling."""
from followup import make, path, truth, lab, read, ROOT, OFFSET, write
from sql_query import connect, emit
from html import escape
from html.parser import HTMLParser
import numpy as np

def record(w,i):
    row={}
    for k,name in enumerate(('location','source')):
        ids=path(w,i,k)
        row[name]=' '.join(map(str,ids))
        row[name+'_flags']=' '.join(str(a) for a in ids if w.marks[k,a])
    row['cleared']=int(w.leaf[2,i])
    return row

def run(db,sql):
    return set(r[0] for r in db.execute(sql))

def page():
    rows=[]
    change=read('change.json')
    learned=(ROOT/'recall.sql').read_text()
    bad=next(r for r in read('followup-choices.json')['items'] if r['mode']=='mixed_neural' and r['task']==63)
    failed=emit(bad)
    assert bad['chosen']==[2,21,28]
    train=make(0,0,1)
    w=make(0,0,2)
    moved=w._replace(last=w.last.copy())
    moved.last[0,change['crate']]=change['new']
    wrong=make(OFFSET+63,0,2)
    db=connect(w)
    before=run(db,learned)
    db.execute('INSERT INTO history VALUES(0,?,?,2)',(change['crate'],change['new']))
    after=run(db,learned)
    assert sorted(before)==change['before'] and sorted(after)==change['after']
    db.close()
    db=connect(wrong)
    error=run(db,failed)
    db.close()
    for tag,world,selection in [('training',train,None),('before',w,before),('after',moved,after),('failure',wrong,error)]:
        target=truth(world)
        for i in range(world.n):
            rows.append(dict(scene=tag,id=i,**record(world,i),target=int(target[i]),prediction='' if selection is None else int(i in selection)))
    misses=[r['id'] for r in rows if r['scene']=='failure' and r['target']!=r['prediction']]
    assert misses==[6,8,21,41,45,61,64,66,74]
    write('sample-records.csv',rows)
    pool=lab(0,1)[0]
    queries=[r for r in read('active-choices.json') if r['mode']=='active' and r['task']==0]
    assert {tuple(t[1] for t in r['trace']) for r in queries}=={(0,24),(0,51)}
    def chain(r,name):
        marked=r[name+'_flags'].split()
        return ' → '.join('<mark>'+a+'</mark>' if a in marked else a for a in r[name].split())
    def stat(b):
        return 'Recall' if b else 'Leave out'
    def case(r,opened=False):
        actual=r['prediction']
        if actual=='':
            badge='Training label'
        elif actual==r['target']:
            badge='Correct'
        else:
            badge='<strong>Missed recall</strong>'
        return f'''<details {"open" if opened else ""}><summary>Parcel {r['id']} · {stat(r['target'] if actual=='' else actual)} <small>{badge}</small></summary>
        <div class="inside"><b>Location</b><div>{chain(r,'location')}</div><b>Source</b><div>{chain(r,'source')}</div>
        <b>Individual clearance</b> {"Yes" if r['cleared'] else "No"} &nbsp; · &nbsp; <b>Correct decision</b> {stat(r['target'])}</div></details>'''
    def show(tag,ids):
        lookup={r['id']:r for r in rows if r['scene']==tag}
        return ''.join(case(lookup[i],True) for i in ids)
    page=['''<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
    <title>Parcel recall · Four worked examples</title>
    <style>
    *{box-sizing:border-box}body{margin:auto;padding:32px 18px 60px;max-width:870px;background:#f7f8f3;color:#172f32;font:16px/1.5 system-ui,sans-serif}
    h1,h2{font-family:Georgia,serif;line-height:1.12;font-weight:500}h1{font-size:2.6em;margin:8px 0 18px}h2{font-size:1.9em;margin:36px 0 12px}
    p{max-width:74ch}b,small,nav a,label{color:#15665f}small{font-size:.84em;font-weight:600}nav{display:flex;flex-wrap:wrap;gap:16px}a{color:inherit}mark{background:#ffe4ae;padding:1px 4px;border-radius:4px;color:#732b00;font-weight:bold}strong{color:#a23e15}
    details{background:white;border:1px solid #d6e4de;border-radius:9px;margin:.4rem 0;overflow:hidden}summary{font-weight:600;padding:11px 15px;cursor:pointer}summary small{float:right}.inside{padding:2px 15px 14px}
    .inside div{font:14px/1.8 ui-monospace,monospace;margin-bottom:6px}pre{padding:12px;overflow:auto;white-space:pre-wrap;overflow-wrap:anywhere}
    th,td{padding:7px;text-align:left;border-bottom:1px solid #cedbd4}table{width:100%;border-collapse:collapse}
    #pre:checked~.post,#post:checked~.pre{display:none}label{font-weight:bold;cursor:pointer;margin-right:14px}
    @media(max-width:520px){summary small{float:none;display:block}table{font-size:14px}h1{font-size:2.1em}}
    </style><body><small>RELATIONAL LEARNER &nbsp; / &nbsp; SAVED RUNS</small>
    <h1>Which parcels should we recall?</h1>
    <nav><a href="#train">Training</a><a href="#move">Move a crate</a><a href="#ask">Two questions</a><a href="#miss">One failure</a><a href="#all">All rows</a></nav>
    <p>Follow the IDs from nearest to farthest. <mark>Highlighted IDs</mark> indicate quarantine on the location path or a flagged batch on the source path. Clearance overrides either condition. The labels and paths are a human-readable rendering of the numbered tables.</p>
    <h2 id="train">1. Training examples</h2><p>These three records came from the same four-level warehouse. The learner saw the full tables and the expected recall list. It did not see the policy text.</p>''',show('training',[0,1,4]),
    '''<h2 id="move">2. Move crate 103</h2><p>Switch between the two SQL results for the same four parcels. The move adds a single new history row for the crate. It changes the parent from 133 to 128. No parcel gets a new scan.</p>
    <input type="radio" name="view" id="pre"><label for="pre">Before · 44 recalls</label>
    <input type="radio" name="view" id="post" checked><label for="post">After · 47 recalls</label>''',
    '<div class="pre">'+show('before',[25,17,56,88])+'</div><div class="post">'+show('after',[25,17,56,88])+'</div>',
    '<details><summary>Learned SQL</summary><pre>'+escape(learned)+'</pre></details>',
    '''<h2 id="ask">3. Which question next?</h2><p>This separate test used two-level training worlds. Either rule could stop at two links or continue to the root. The learner selected IDs. These questions translate its requests for the correct recall decision.</p>
    <table><tr><th>When asked</th><th>Parcel</th><th>Quarantine depth</th><th>Flagged batch depth</th></tr>''']
    for when,i in [('First',0),('If 0 is recalled',51),('If 0 is excluded',24)]:
        depths=[', '.join(str(j+1) for j,a in enumerate(path(pool,i,k)) if pool.marks[k,a]) or 'None' for k in (0,1)]
        page.append(f'<tr><td>{when}</td><td>{i}</td><td>{depths[0]}</td><td>{depths[1]}</td></tr>')
    page.extend(['''</table><p>If 0 is recalled, the location rule reaches beyond two levels. Then 24 is already a recall, whatever the batch rule is. Asking about 51 isolates that rule.</p>
    <h2 id="miss">4. A failure in a different warehouse</h2><p>Follow-up task 63, test warehouse 0. The selected query stopped after two links on the source path. Parcel 6 had a flagged batch at link five. The query omitted nine parcels out of 35 that required recall.</p>''',show('failure',[6,1]),
    '<details><summary>SQL that missed nine parcels</summary><pre>'+escape(failed)+'</pre></details>',
    '<h2 id="all">All 336 sample records</h2><p>Parcel IDs are local to a warehouse. Before and after use the same IDs. Open a group to inspect any record.</p>'])
    for key,title in [('training','Training warehouse'),('before','Before move'),('after','After move'),('failure','Failed warehouse')]:
        subset=[r for r in rows if r['scene']==key]
        page.append(f'<details><summary>{title} · {len(subset)} records</summary>'+''.join(case(r) for r in subset)+'</details>')
    page.append('</body></html>')
    html=''.join(page)
    assert html.count('<details')==html.count('</details>')
    HTMLParser().feed(html)
    (ROOT/'samples.html').write_text(html)
    print(len(rows),len(error),sum(truth(wrong)),len(misses),len(html))
if __name__=='__main__':page()
