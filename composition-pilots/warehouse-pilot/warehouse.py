"""Three commands, one fixed simulator. The test search has no access to the exact solver."""
import collections, json, random, time
from pathlib import Path
HOME=Path(__file__).resolve().parent
CELLS=tuple(8*y+x for y in range(1,7) for x in range(1,7))
BORDER=frozenset(range(64)).difference(CELLS)
STEP=(-8,1,8,-1)
ACTIONS='FLR'

def move(s,action,walls):
    p,d,b=s
    if action=='L': return (p,(d-1)%4,b)
    if action=='R': return (p,(d+1)%4,b)
    assert action=='F'
    q=p+STEP[d]
    if q in walls: return None
    if q in b:
        to=q+STEP[d]
        if to in walls or to in b: return None
        b=(to,) if len(b)==1 else tuple(sorted((to,b[1] if b[0]==q else b[0])))
    return (q,d,b)

def exact(start,goals,walls,limit=None):
    # Breadth-first search. An off-goal crate stuck against perpendicular walls can never move.
    locked={c for c in CELLS if c not in goals and (c-1 in walls or c+1 in walls) and
            (c-8 in walls or c+8 in walls)}
    if locked.intersection(start[2]): return None,0
    frontier=collections.deque([start])
    parent={start:None}
    calls=0
    while frontier:
        state=frontier.popleft()
        if state[2]==goals:
            path=[]
            while parent[state]:
                state,a=parent[state]
                path.append(a)
            return ''.join(reversed(path)),calls
        for a in ACTIONS:
            if calls==limit: return None,calls
            calls+=1
            new=move(state,a,walls)
            if new is None or new in parent: continue
            if new[2] is not state[2] and locked.intersection(new[2]): continue
            parent[new]=(state,a)
            frontier.append(new)
    return None,calls

def unpack(row):
    return (row['robot'],row['heading'],tuple(row['boxes'])),tuple(row['goals']),BORDER.union(row['walls'])

def replay(row,path):
    # Independent check in (x,y) coordinates, including all intermediate positions.
    xy=lambda i:(i%8,i//8)
    x,y=xy(row['robot'])
    d=row['heading']
    boxes=set(map(xy,row['boxes']))
    available=set(map(xy,set(CELLS)-set(row['walls'])))
    for c in path:
        if c=='F':
            dx,dy=((0,-1),(1,0),(0,1),(-1,0))[d]
            x,y=x+dx,y+dy
            assert (x,y) in available
            if (x,y) in boxes:
                assert (x+dx,y+dy) in available-boxes
                boxes.remove((x,y))
                boxes.add((x+dx,y+dy))
        else:
            assert c in 'LR'
            d=(d+{'L':-1,'R':1}[c])%4
    assert boxes==set(map(xy,row['goals']))

def make(split,n,count,minimum,seed,excluded):
    rng=random.Random(seed)
    data=[]
    t=time.perf_counter()
    calls=attempts=0
    while len(data)<count:
        attempts+=1
        a=rng.sample(CELLS,5+2*n)
        wall=tuple(sorted(a[:4]))
        if wall in excluded: continue
        row=dict(id=len(data),walls=wall,robot=a[4],heading=rng.randrange(4),
                 boxes=sorted(a[5:5+n]),goals=sorted(a[5+n:]))
        path,cost=exact(*unpack(row))
        calls+=cost
        if not path or len(path)<minimum: continue
        row['shortest']=len(path)
        if split=='practice': row['path']=path
        replay(row,path)
        data.append(row)
        excluded.add(wall)
    (HOME/(split+'.json')).write_text(json.dumps(data,separators=(',',':'))+'\n')
    record=dict(split=split,puzzles=len(data),generated=attempts,solver_calls=calls,seconds=round(time.perf_counter()-t,3))
    print(record,flush=True)
    return record

if __name__=='__main__':
    seen=set()
    counts=[make('practice',1,3000,6,7321,seen),make('test',2,300,12,98231,seen)]
    (HOME/'generation.json').write_text(json.dumps(counts,indent=2)+'\n')
