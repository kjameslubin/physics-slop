"""Translate the chosen features and the fitted truth table to SQLite."""
from algebra import FIELDS
import sqlite3
from itertools import product
import numpy as np

def emit(r):
    ctes=[]
    tests=[]
    for i,f in enumerate(r['chosen']):
        spec=FIELDS[f]
        if spec[0]=='parcel':
            tests.append(f'has_{spec[1]}')
            continue
        which,hops,k,j=spec
        order={'first':'MIN','last':'MAX','ever':None}[which]
        filt=f'kind = {k}'
        if order:
            filt+=f''' AND stamp = (
            SELECT {order}(h.stamp) FROM history h
            WHERE h.kind = x.kind AND h.child = x.child
        )'''
        ctes.append(f'''edges{i} AS (
    SELECT child, parent FROM history x
    WHERE {filt}
)''')
        if hops=='recursive':
            ctes.append(f'''hit{i}(node) AS (
    SELECT node FROM marks WHERE flag = {j}
    UNION
    SELECT e.child FROM edges{i} e JOIN hit{i} h ON h.node = e.parent
)''')
        else:
            branches=[]
            for n in range(hops):
                joins=' '.join(f'JOIN edges{i} e{u} ON e{u}.child = e{u-1}.parent' for u in range(1,n+1))
                branches.append(f'SELECT e0.child FROM edges{i} e0 {joins} JOIN marks m ON m.node = e{n}.parent WHERE m.flag = {j}')
            ctes.append(f'hit{i}(node) AS ('+' UNION '.join(branches)+')')
        tests.append(f'id IN (SELECT node FROM hit{i})')
    # Enumerate the prime implicants of the learned three-input truth table.
    def valid(term):
        return all(r['code'] & (1<<(4*a+2*b+c)) for a,b,c in product((0,1),repeat=3)
                   if all(t==2 or t==z for t,z in zip(term,(a,b,c))))
    terms=[]
    for term in product((0,1,2),repeat=3):
        if not valid(term) or any(valid(term[:j]+(2,)+term[j+1:]) for j in range(3) if term[j]!=2):
            continue
        clause=[('' if t else 'NOT ')+f'({v})' for t,v in zip(term,tests) if t!=2]
        terms.append('('+' AND '.join(clause or ['1'])+')')
    return ('WITH RECURSIVE\n'+',\n'.join(ctes)+'\n' if ctes else '')+'SELECT id FROM parcels\nWHERE '+'\n   OR '.join(terms or ['0'])+'\nORDER BY id;\n'

DDL="""CREATE TABLE parcels(id INTEGER PRIMARY KEY,has_0 INTEGER,has_1 INTEGER,has_2 INTEGER,has_3 INTEGER);
CREATE TABLE marks(node INTEGER,flag INTEGER);
CREATE TABLE history(kind INTEGER,child INTEGER,parent INTEGER,stamp INTEGER,PRIMARY KEY(kind,child,stamp));
"""
def connect(w):
    db=sqlite3.connect(':memory:')
    db.executescript(DDL)
    db.executemany('INSERT INTO parcels VALUES(?,?,?,?,?)',[(i,*map(int,w.leaf[:,i])) for i in range(w.n)])
    db.executemany('INSERT INTO marks VALUES(?,?)',[(int(i),int(j)) for j,i in zip(*w.marks.nonzero())])
    db.executemany('INSERT INTO history VALUES(?,?,?,?)',[(k,i,int(a[k,i]),t) for t,a in enumerate([w.first,w.last]) for k in range(3) for i in range(a.shape[1])])
    return db
