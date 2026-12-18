"""Small functional language. A record consists of bytes and integer fields."""
from itertools import islice

def wire(v):
    return v if type(v) is bytes else str(v).encode('ascii')

def select(row,condition):
    j,rule,value=condition
    s=wire(row[j]);b=bytes.fromhex(value)
    if rule=='eq':return s==b
    if rule=='has':return b in s
    if rule=='end':return s.endswith(b)
    if rule=='start':return s.startswith(b)
    raise ValueError(rule)

def interpret(program,source):
    if program[0][0]!='read' or program[-1][0]!='write':raise ValueError('invalid boundaries')
    cap=program[0][1]
    rows=list(islice(source,cap)) if cap else list(source)
    for tag,*param in program[1:-1]:
        if tag in ('keep','omit'):
            rows=[r for r in rows if select(r,param)==(tag=='keep')]
        elif tag=='sort':
            j,down=param
            rows.sort(key=lambda r:r[j],reverse=down)
        elif tag=='reverse':rows.reverse()
        elif tag in ('prepend','append'):
            f,j,v,t=param
            part=bytes([t])
            def affix(r):
                a=wire(r[f])
                if wire(r[j]).hex()==v:a=a+part if tag=='append' else part+a
                return (*r[:f],a,*r[f+1:])
            rows=[affix(r) for r in rows]
        else:raise ValueError(tag)
    _,field,sep=program[-1]
    trailer=bytes([sep]) if sep is not None else b''
    return b''.join(wire(r[field])+trailer for r in rows)

def compose(base,edits,priority):
    # Positions are gaps in the original program. Multiple inserts in a gap
    # run in priority order, regardless of how the options were spelled.
    result=[]
    for i,op in enumerate(base):
        remove=False
        for key in priority:
            if key not in edits:continue
            kind,pos,body=edits[key]
            if pos!=i:continue
            if kind=='insert':result.append(body)
            elif kind=='delete':remove=True
            else:raise ValueError(kind)
        if not remove:result.append(op)
    return result

def apply(model,ids,source):
    return interpret(compose(model['base'],{k:model['edits'][k] for k in ids},model['priority']),source)
