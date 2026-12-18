"""Run the same replay with an explicit SQLite materialization hint."""
import audit
from audit import ROOT,read,OFFSET,Counter,json
def optimized(r):
    return raw(r).replace(' AS (',' AS MATERIALIZED (')
raw=audit.emit
if __name__=='__main__':
    audit.emit=optimized
    c=Counter()
    for prefix,shift in [('',0),('followup-',OFFSET)]:
        items=read(prefix+'choices.json')['items']
        audit.replay(items,shift,c)
        audit.matches(prefix+'scores.csv',items)
        print(prefix,'checked',flush=True)
    audit.controls(c)
    (ROOT/'recall-fast.sql').write_text((ROOT/'recall.sql').read_text().replace(' AS (',' AS MATERIALIZED ('))
    (ROOT/'audit-fast.json').write_text(json.dumps(dict(c),indent=2)+'\n')
    print(c)
