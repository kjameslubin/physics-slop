"""The supplied relational grammar. Predicates are computed in shared batches."""
from world import np
FIELDS=[('parcel',j) for j in range(4)]+[(which,n,k,j) for which in ['last','first','ever']
    for n in [1,2,'recursive'] for k in range(3) for j in range(4)]
def predicates(w):
    size=w.last.shape[1]
    bank=[w.leaf]
    for which in ('last','first','ever'):
        for n in (1,2,'recursive'):
            a=np.zeros((3,4,w.marks.shape[1]),bool)
            for _ in range(w.depth if n=='recursive' else n):
                reachable=a|w.marks
                a[:,:,:size]=np.take_along_axis(reachable,
                     (w.first if which=='first' else w.last)[:,None,:],axis=2)
                if which=='ever':
                    a[:,:,:size]|=np.take_along_axis(reachable,w.first[:,None,:],axis=2)
            bank.append(a[:,:,:w.n].reshape(12,w.n))
    return np.vstack(bank)

def table(worlds):
    return np.hstack([predicates(w) for w in worlds])

def predict(X,chosen,code):
    a,b,c=X[list(chosen)].astype('int32')
    return ((code>>(4*a+2*b+c))&1).astype(bool)
