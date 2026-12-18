"""An eight-instruction machine. Rows are negative node IDs and values are positive."""
from collections import defaultdict

OPS=('step0','step1','step2','step3','save','mask','negate','pop')
CURSOR=('next','step','save','mask','negate','pop')
class Machine:
    def __init__(self,rows,presence=False,indexed=(0,1,2,3)):
        self.rows=rows;self.width=len(rows[0])
        self.presence=presence
        self.adj={}
        for i in indexed:
            links=defaultdict(list)
            for j,row in enumerate(rows,1):links[row[i]].append(-j)
            self.adj[i]=links

    def step(self,mapping,i):
        if not mapping:return {}
        if next(iter(mapping))<0:
            out={}
            for node,value in mapping.items():
                k=self.rows[-node-1][i]
                out[k]=out.get(k,0)+value
        elif i in self.adj:
            links=self.adj[i]
            out={r:v for key,v in mapping.items() for r in links.get(key,())}
        else:
            out={-j:mapping[row[i]] for j,row in enumerate(self.rows,1) if row[i] in mapping}
        if self.presence:return {k:(1 if v>0 else -1) for k,v in out.items()}
        return out

    def run(self,program,q,trace=None):
        active={q:1}; saved={}; output=[]; cursor=0
        for op in program:
            if op=='next':cursor=(cursor+1)%self.width
            elif op=='step':active=self.step(active,cursor)
            elif op.startswith('step'):active=self.step(active,int(op[4:]))
            elif op=='save':saved=active.copy()
            elif op=='mask':active={k:v for k,v in active.items() if k not in saved}
            elif op=='negate':active={k:-v for k,v in active.items()}
            elif op=='pop':
                if active:
                    k=min(active,key=lambda x:(active[x],x))
                    output.append(k)
                    del active[k]
            else:raise ValueError(op)
            if trace is not None:
                pairs=sorted((v,k) for k,v in active.items())
                trace.append(dict(op=op,cursor=cursor,active=len(active),saved=len(saved),least=pairs[:7],output=output.copy()))
        return tuple(output)
