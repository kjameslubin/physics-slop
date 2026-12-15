"""Check the rectangular duality used for the direct log-normal lower bound."""
from itertools import product

def generators(w,d):
    J = [sum(1 << (w*v+u)
             for u in (x,x+1) for v in (y,y+1) if 0<=u<w)
         for y in range(d-1) for x in range(-(y%2),w,2)]
    L = [sum(1 << (w*v+u)
             for u in (x,x+1) for v in (y,y+1) if 0<=v<d)
         for x in range(w-1) for y in range(-((x+1)%2),d,2)]
    return J,L

def basis(rows):
    b={}
    for row in rows:
        while row:
            j=row.bit_length()
            if j not in b:
                b[j]=row
                break
            row ^= b[j]
    return b

def rank(rows):
    return len(basis(rows))

def verify(w,d):
    J,L=generators(w,d)
    F=(1<<w)-1
    left=sum(1<<(w*y) for y in range(d))
    assert rank(J)==len(J) and rank(L)==len(L)
    assert len(J)+len(L)==w*d-1
    assert all((j&l).bit_count()%2==0 for j in J+[F] for l in L)
    assert all((left&j).bit_count()%2==0 for j in J)
    assert (left&F).bit_count()%2
    # Embed at the left of an odd square.
    if d>=w:
        full=generators(d,d)[0]
        def shrink(x):
            return sum(((x>>(d*y))&F)<<(w*y) for y in range(d))
        assert [shrink(j) for j in full if shrink(j)]==J
    if w*d<=16:
        n=1<<(w*d)
        for marks in range(n):
            has_z = rank([j&marks for j in J]+[F&marks]) > rank([j&marks for j in J])
            blank=n-1-marks
            has_x = rank([l&blank for l in L]+[left&blank]) > rank([l&blank for l in L])
            assert has_x != has_z
        print(w,d,n,'mark sets passed')
if __name__=='__main__':
    if not __debug__:
        raise RuntimeError('Assertions required')
    for w,d in product((3,5,7,9,15,31),repeat=2):
        verify(w,d)
    print('36 rectangular geometries passed')
