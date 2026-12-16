"""Exact finite checks for NOISE.md and NOISE_PARITY.md. Python standard library."""
from collections import Counter
from fractions import Fraction as Q
from functools import lru_cache
from itertools import combinations, product
from math import comb, factorial, isqrt, prod

GOAL = Q(9, 10)
RELIABLE = Q(99, 100)
ETA = Q(1, 10)
RHO = 1 - 2*ETA


def basis(degree):
    return [(i,t-i) for t in range(degree+1) for i in range(t+1)]


# Binomial-basis polynomial certificates. No numerical optimizer is needed.
F = dict(zip(basis(5), [Q(x,1440) for x in (
    180, 1260,-180, -1170,-1260,360, 1710,1170,2020,-540,
    -2070,-1539,-1053,-2052,804, 1710,1386,1017,723,1224,0)]))
G = dict(zip(basis(4), [Q(x,2160) for x in (
    4320, -4320,-4200, 6480,4335,6300, -7992,-5378,-3880,-5946,
    6588,4701,3336,2601,3492)]))


def charge(a,b):
    # Constant and coefficient of V in the upper-bound table.
    if a == 0:
        if b <= 3:
            return [(Q(1,8),2),(1,0),(Q(17,16),1),(Q(3,2),0)][b]
        return 1+Q(b,4),Q(1,4)
    if a == 1:
        return (0,Q(1,2*(9-b))) if b<=7 else (Q(b,18),Q(1,18))
    if a == 2:
        return Q(b,2)+Q(b,36)+Q(1,8),1+Q(1,36)
    return b+Q(1,8),2


def verify_polynomials():
    # For a >= 12 or b >= 12 the charge is polynomial in that variable.
    # Check forward differences at the boundary. Newton expansion extends
    # this check to every nonnegative integer, including both infinite axes.
    for which,poly in enumerate((F,G)):
        deg = 5-which
        @lru_cache(None)
        def slack(a,b):
            return sum(c*comb(a,i)*comb(b,j) for (i,j),c in poly.items())-charge(a,b)[which]
        for a,b in product(range(13), repeat=2):
            for i in range(1+deg*(a==12)):
                for j in range(1+deg*(b==12)):
                    diff = sum((-1)**(i+j-r-s)*comb(i,r)*comb(j,s)*slack(a+r,b+s)
                               for r in range(i+1) for s in range(j+1))
                    assert diff>=0, (which,a,b,i,j,diff)
    print('Both polynomial certificates hold on the entire nonnegative lattice.')


class Parity:
    """Uniform transcript identity and exact joint moments up to order five."""
    def __init__(self,d,m,k):
        self.d,self.m,self.k = d,m,k
        self.n,self.u = 1<<d,1<<m
        self.volume = [comb(m,i) for i in range(m+1)]
        D = [9**(m-i)-9**i for i in range(m+1)]
        self.scale = Q(self.u*D[k],2*self.n*10**m)
        self.w = [Q(x,D[k]) for x in D]
        dist = [min(i,m-i) for i in range(m+1)]
        a = [int(j<k) for j in dist]
        b = [int(j==k) for j in dist]
        t = [x if j>k else Q(0) for x,j in zip(self.w,dist)]
        self.fn = dict(a=a,b=b,h=[i+j for i,j in zip(a,b)],
                       s=[y*(1 if x>0 else -1) for x,y in zip(D,b)],
                       t=t,u=list(map(abs,t)),v=[x*x for x in t],z=[x**4 for x in t])
        self.transform = {}
        self.cache = {}
        # K_l(i) = sum over words of weight l of a character of weight i.
        # Integer recurrence checked against the direct binomial sum on toy cases.
        for key,values in self.fn.items():
            spectrum = []
            for i in range(m+1):
                row = [1,m-2*i]
                for j in range(1,m):
                    v = (m-2*i)*row[j]-(m-j+1)*row[j-1]
                    assert v%(j+1)==0
                    row.append(v//(j+1))
                spectrum.append(sum(x*y for x,y in zip(values,row)))
            self.transform[key]=spectrum

    def tuples(self,r):
        return self.n*prod(self.n-(1<<j) for j in range(r-1)) if r else 1

    def independent(self,s):
        return prod(Q(self.transform[x][0],self.u) for x in s)

    def relation(self,s):
        assert len(s)==4
        return sum(Q(count,self.u**4)*prod(self.transform[x][i] for x in s)
                   for i,count in enumerate(self.volume))

    def moment(self,keys):
        # Expected sum over ordered, distinct slope indices.
        keys = ''.join(sorted(keys))
        if keys in self.cache:
            return self.cache[keys]
        r=len(keys)
        assert r<=5
        answer = self.tuples(r)*self.independent(keys)
        for sub in combinations(range(r),4):
            dep = ''.join(keys[i] for i in sub)
            rest = ''.join(keys[i] for i in range(r) if i not in sub)
            answer += self.tuples(r-1)*self.relation(dep)*self.independent(rest)
        self.cache[keys]=answer
        return answer

    def polynomial(self,poly,extra=''):
        return sum(c*self.moment('a'*i+'b'*j+extra)/factorial(i)/factorial(j)
                   for (i,j),c in poly.items())

    def prefix(self,upper):
        # Layers above the pivot, with the last layer extended to zero
        # for the upper bound only.
        n=self.n
        out=0
        for i in range(self.k):
            p=Q(2*sum(self.volume[:i+1]),self.u)
            piece = n*p-comb(n,2)*p**2
            if upper:
                piece += Q(3,2)*comb(n,3)*p**3
            out += piece*(self.w[i]-(0 if upper and i==self.k-1 else self.w[i+1]))
        return out

    def fourth(self):
        return self.moment('z')+3*self.moment('vv')+self.tuples(3)*self.relation('tttt')

    def upper(self):
        assert self.w[self.k-1]>=9
        # Only negative signed products can increase the cross-term bound.
        bad_pair = Q(self.tuples(3),4)*(self.relation('bbuu')-self.relation('sstt'))
        bad_triple = Q(self.tuples(3),24)*(self.relation('bbbu')-self.relation('ssst'))
        assert min(bad_pair,bad_triple)>=0
        base=self.prefix(True)+self.polynomial(F)+self.polynomial(G,'v')
        corr=self.scale*(base+Q(27,128)*self.fourth()+bad_pair+bad_triple)
        return (1+corr)/2

    def lower(self):
        # Bonferroni through 4, 3, and 2 terms, respectively.
        hit=sum((-1)**(i-1)*self.moment('h'*i)/factorial(i) for i in range(1,5))
        second=sum((-1)**i*self.moment('v'+'h'*i)/factorial(i) for i in range(4))
        fourth=sum(Q((-1)**i,factorial(i))*(self.moment('z'+'h'*i)+
                   3*self.moment('vv'+'h'*i)) for i in range(3))
        fourth+=self.tuples(3)*self.relation('uuuu')
        assert second>0 and fourth>0
        # Exact floor of a square root, rounded DOWN at 15 decimal places.
        rad=second**3/fourth
        gain=Q(isqrt((10**30*rad.numerator)//rad.denominator),10**15)
        assert gain**2<=rad<(gain+Q(1,10**15))**2
        return (1+self.scale*(self.prefix(False)+hit+gain))/2


def transition_bounds(d,m,a):
    # Section 6. Compare information densities without taking logarithms.
    assert a>0 and a%2==0
    prior=1<<(d+1)
    total=10**m
    low=high=bad=0
    for k in range(m+1):
        word=9**(m-k)
        mass=comb(m,k)*word
        if word*(1<<m)>=prior*total*(1<<a):
            low+=mass
        if word*(1<<(m+a))>prior*total:
            high+=mass
        if 2*k>=m:
            bad+=mass
    return ((1+Q(low-2*bad,total))/2-Q(1,1<<a),
            (1+Q(high,total)+Q(1,1<<(a//2)))/2)


def tiny_parity():
    # Direct enumeration of masks, labels, both offsets and the test query.
    # Also check joint moments against the raw affine evaluations.
    for d,m,k in [(2,5,1),(3,3,1)]:
        p=Parity(d,m,k)
        n=p.n
        for key,values in p.fn.items():
            for i in range(m+1):
                assert p.transform[key][i]==sum((-1)**((z&((1<<i)-1)).bit_count())*
                    values[z.bit_count()] for z in range(1<<m))
        raw=walsh=denom=tail4=0
        divisor=9**(m-k)-9**k
        sums=Counter()
        # Count by the number of small, pivot, and remaining entries.
        for masks in product(range(n),repeat=m):
            vectors=[sum(((q&x).bit_count()%2)<<j for j,q in enumerate(masks)) for x in range(n)]
            for y in range(1<<m):
                counts=[(y^v).bit_count() for v in vectors]
                h=sum(p.fn['h'][i] for i in counts)
                a=sum(p.fn['a'][i] for i in counts)
                b=h-a
                v=sum(p.fn['v'][i] for i in counts)
                sums[a,b]+=1
                sums[a,b,'v']+=v
                weights=[(9**(m-i),9**i) for i in counts]
                for query in range(n):
                    plus=minus=tail=0
                    for x,(u0,u1) in enumerate(weights):
                        if (query&x).bit_count()%2:
                            u0,u1=u1,u0
                        plus+=u0
                        minus+=u1
                        if k<counts[x]<m-k:
                            tail+=u0-u1
                    raw+=max(plus,minus)
                    denom+=plus+minus
                    walsh+=abs(plus-minus)
                    tail4+=tail**4
        assert 2*raw==denom+walsh
        assert Q(denom,n**(m+1))==2*n*10**m
        assert Q(2*raw,denom)-1==p.scale*Q(walsh,n**(m+1)*p.u*divisor)
        assert Q(tail4,n**(m+1)*p.u*divisor**4)==p.fourth()
        for extra,deg in [('',5),('v',4)]:
            for i,j in basis(deg):
                value=sum(count*comb(key[0],i)*comb(key[1],j)
                          for key,count in sums.items() if len(key)==2+len(extra))
                assert Q(value,n**m*p.u)==p.moment('a'*i+'b'*j+extra)/factorial(i)/factorial(j)
        assert Q(raw,denom)<=p.upper()
        if d==2:
            assert p.lower()<=Q(raw,denom)
        for a in (2,4,6):
            low,high=transition_bounds(d,m,a)
            assert low<=Q(raw,denom)<=high
        print('Direct Bayes enumeration and all mixed moments:',d,m,float(Q(raw,denom)))


def check_parity():
    verify_polynomials()
    tiny_parity()
    for d,m,k in [(8,20,3),(64,133,16)]:
        upper=Parity(d,m-1,k).upper()
        lower=Parity(d,m,k).lower()
        assert upper<GOAL<lower
        assert upper <= Q('0.8998573' if d==8 else '0.8999717')
        assert lower >= Q('0.9027104' if d==8 else '0.9005226')
        print(f'd={d}: upper certificate at {m-1} ~ {float(upper):.12%}, '
              f'lower at {m} ~ {float(lower):.12%}')
    assert (415+1)*256==13*1024*8 and 415+256==671
    informed=transition_bounds(415,1024,16)[0]
    blind=transition_bounds(671,1024,28)[1]
    assert informed>Q('.999871') and blind<Q('.500153')
    print('1024 labels, inherited lower and uninformed upper ~',float(informed),float(blind))


@lru_cache(None)
def majority(n,p=ETA):
    """Error with independent votes. A tie is decided once with a fair coin."""
    if n==0:
        return Q(1,2)
    if n%2==0:
        return majority(n-1,p)
    return sum(comb(n,i)*p**i*(1-p)**(n-i) for i in range(n//2+1,n+1))


def binom(n,i,p):
    return comb(n,i)*p**i*(1-p)**(n-i)


def direct_graph(n,edges,hidden):
    # Enumerate clean projects first, then collect noisy transcript masses.
    # Each column is the signed joint mass for one clean target.
    tests=[e for e in combinations(range(n),2) if e not in edges]
    m=len(edges)
    sums=[[0]*(len(tests)+1) for _ in range(1<<m)]
    for signs in product((1,-1),repeat=n):
        for s in ((1,-1) if hidden else (1,)):
            train=sum((s*signs[i]*signs[j]<0)<<l for l,(i,j) in enumerate(edges))
            truth=[s]+[s*signs[i]*signs[j] for i,j in tests]
            for y,row in enumerate(sums):
                likelihood=9**(m-(y^train).bit_count())
                for j,value in enumerate(truth):
                    row[j]+=likelihood*value
    den=10**m*(1<<(n+int(hidden)))
    corr=[Q(sum(abs(x) for x in col),den) for col in zip(*sums)]
    return (1+corr[0])/2,(1+sum(corr[1:])/len(tests))/2


def chain(n):
    return (1+sum((n-j)*RHO**j for j in range(2,n))/comb(n-1,2))/2


def swap(n):
    return (1+(comb(n-4,2)*RHO**5+2*(n-4)*RHO**3)/comb(n-1,2))/2


def joint(t,s):
    return (1+(1-2*majority(t,(1-RHO**2)/2))*(1-2*majority(s,(1-RHO**3)/2)))/2


def check_graph():
    star=(1+RHO**2)/2
    pe=(1-RHO**3)/2
    assert star==Q('.82') and pe==Q('.244')
    for n in (4,5,6):
        spokes=[(0,i) for i in range(1,n)]
        assert direct_graph(n,spokes,False)==(1,star)
        assert direct_graph(n,[(i,i+1) for i in range(n-1)],False)==(1,chain(n))
        assert direct_graph(n,spokes,True)==(Q(1,2),Q(1,2))
        assert direct_graph(n,spokes[:-1]+[(1,2)],True)==(1-pe,swap(n))
    print('n=100 chain, star, hidden S after swap:',*[float(x) for x in (chain(100),star,swap(100))])
    assert 1-majority(2,1-star)<GOAL<1-majority(3,1-star)==Q('.914464')
    for target,count in [(GOAL,5),(RELIABLE,19)]:
        assert 1-majority(count-1,pe)<target<=1-majority(count,pe)
    assert 1-majority(4)<RELIABLE<=1-majority(5)
    print('S success from triangles:',[(s,float(1-majority(s,pe))) for s in (1,3,5,17,19)])
    for reliability,minimum in [(Q(1,2),13),(RELIABLE,21)]:
        choices=[(t+s-1,t,s) for t in range(1,minimum+2) for s in range(minimum+1)
                 if t+s-1<=minimum and joint(t,s)>=GOAL and 1-majority(s,pe)>=reliability]
        assert min(choices)[0]==minimum
        print('Optimal separate paths and triangles (rank, paths, triangles):',choices)
    assert joint(3,13)<GOAL<=joint(3,15)
    print('Joint accuracy at (3,19):',float(joint(3,19)))
    # Finite all-graph necessary rank and one simultaneous construction.
    n=100
    bound=lambda r: (RHO*n+Q('.288')*r)**2 >= (2*GOAL-1)*(n*(n-1)-2*(n-1+r))
    assert not bound(27) and bound(28)
    assert all(1-2*majority(d)<=RHO+Q('.144')*(d-2) for d in range(2,6))
    assert RHO+Q('.144')*2>=1
    assert (RHO+Q('.288')*Q('.32787'))**2<2*GOAL-1<(RHO+Q('.288')*Q('.32788'))**2
    assert n-3>=2*19 and 3*(n-3)+3+19==313
    assert 313-n+1==214
    safe=1-majority(3,1-star)-majority(19,pe)
    assert safe>Q('.9070378')
    print('Three hubs, 19 extra leaf links, accuracy lower bound ~',float(safe))


def allocation(copies):
    # Probability of at most floor(h/10) errors after independent hard decisions.
    probs=[Q(1)]+[Q(0)]*(len(copies)//10)
    for count in copies:
        p=majority(count)
        probs=[x*(1-p)+(probs[j-1]*p if j else 0) for j,x in enumerate(probs)]
    return sum(probs),1-sum(map(majority,copies))/len(copies)


def best_repetition(h,budget):
    # Balance positive odd allocations and try every possible number omitted.
    opts=[(allocation([0]*h),[0]*h)]
    for active in range(1,min(h,budget)+1):
        pairs,rem=divmod((budget-active)//2,active)
        small=2*pairs+1
        counts=[0]*(h-active)+[small]*(active-rem)+[small+2]*rem
        opts.append((allocation(counts),counts))
    return max(opts)


def best_four(n):
    # Four equiprobable messages. Complementing a column preserves distances.
    # Singleton multiplicities can be sorted by permuting the four messages.
    likelihood=[9**(n-i) for i in range(n+1)]
    best=0
    for cuts in combinations(range(n+6),6):
        bars=(-1,)+cuts+(n+6,)
        counts=tuple(b-a-1 for a,b in zip(bars,bars[1:]))
        if counts[:4]!=tuple(sorted(counts[:4])):
            continue
        words=[0]*4
        pos=0
        for size,mask in zip(counts,(1,2,4,8,3,5,9)):
            block=((1<<size)-1)<<pos
            for i in range(4):
                if (mask>>i)&1:
                    words[i]|=block
            pos+=size
        a,b,c,d=words
        score=sum(likelihood[min((y^a).bit_count(),(y^b).bit_count(),
                                 (y^c).bit_count(),(y^d).bit_count())] for y in range(1<<n))
        if score>best:
            best,where=score,counts
    return Q(best,4*10**n),where


def null_test(n):
    # Most likely noise patterns first, allowing a fractional last shell.
    mass=sum((4-i)*comb(32,i) for i in range(4))/Q(4*10-32,10)
    assert mass==7565
    remaining=mass*2**n/2**32
    success=0
    for i in range(n+1):
        take=min(remaining,comb(n,i))
        success+=take*9**(n-i)
        remaining-=take
    assert remaining==0
    return success/10**n


def channel_success(n,bits):
    # Average correct decoding for a random linear code, ties included.
    success=Q(0)
    below=0
    for i in range(n+1):
        shell=comb(n,i)
        loss=Q(((1<<bits)-1)*(2*below+shell),2**(n+1))
        success+=binom(n,i,ETA)*max(0,1-loss)
        below+=shell
    return success


def exp_minus_upper(x):
    return 1/sum(x**i/factorial(i) for i in range(40))


def check_reuse():
    for h in (2,32):
        raw,mean=allocation([1]*h)
        assert mean==GOAL and raw==sum(binom(h,i,ETA) for i in range(h//10+1))
        catastrophe=sum(binom(h,i,ETA) for i in range(h//2,h+1))
        print(h,'checks: mean, pass, probability of at least half lost:',
              float(mean),float(raw),float(catastrophe))
    for i in range(1,103,2):
        assert majority(i+1)==sum(binom(i+1,j,ETA) for j in range((i+1)//2+1,i+2))+binom(i+1,(i+1)//2,ETA)/2
        for j in range(i+4,103,2):
            p,q=majority(i),majority(j)
            a,b=majority(i+2),majority(j-2)
            assert a*b<=p*q and (1-a)*(1-b)>=(1-p)*(1-q)
    for h,budget,optimal in [(2,14,[7,7]),(32,102,[3]*29+[5]*3)]:
        (low,_),_=best_repetition(h,budget-1)
        (high,mean),copies=best_repetition(h,budget)
        assert low<RELIABLE<=high and copies==optimal and mean>=GOAL
        print('Repetition',h,budget,'pass before and after, mean:',float(low),float(high),float(mean))
    # Bound exp(-x) by the reciprocal of a truncated exponential series.
    exponent=(Q('307.2')**2)/(4*512)
    assert exponent==Q('46.08') and exp_minus_upper(exponent)<Q(1,2**60)
    low,lo=best_four(10)
    high,hi=best_four(11)
    assert low==Q('.9872048016') and high==Q('.99256172688')
    assert hi==(0,0,0,0,3,4,4) and low+Q(2*2**10,2**60)<RELIABLE<high
    print('Best four-message successes at 10 and 11:',float(low),lo,float(high),hi)
    assert null_test(56)<RELIABLE<=null_test(57)
    fail3=Q(4,10000)
    fail2=Q(1,2)
    assert sum(comb(32,i) for i in range(3))==529 and 529+comb(32,3)==5489
    assert exp_minus_upper(Q(5489,512))/fail3+exp_minus_upper(Q(529,512))/fail2<1
    channel=channel_success(72,23)
    success=channel*(1-fail3)
    mean=channel*(1-Q(2,32)-fail2/32-fail3)
    assert channel>Q('.990414') and success>=RELIABLE and mean>=GOAL
    print('32 checks: 56-bit upper, 72-bit channel, pass and mean lower estimates:',
          *map(float,(null_test(56),channel,success,mean)))


def check_offsets():
    # Joint law after differencing two labels against a common first example.
    p=both=0
    for a,b,c in product(range(2),repeat=3):
        mass=ETA**(a+b+c)*(1-ETA)**(3-a-b-c)
        p+=mass*(a^b)
        both+=mass*(a^b)*(a^c)
    assert p==Q('.18') and both-p*p==ETA*(1-ETA)*RHO**2==Q('.0576')
    for d,want in ((8,11),(64,67)):
        rank=Counter({0:Q(1)})
        for m in range(1,want+1):
            corr=sum(prob*Q(1,1<<(d-r)) for r,prob in rank.items())
            assert ((1+corr)/2>=GOAL)==(m==want)
            nxt=Counter()
            for r,prob in rank.items():
                same=Q(1,1<<(d-r))
                nxt[r]+=prob*same
                if r<d:
                    nxt[r+1]+=prob*(1-same)
            rank=nxt
    assert 56*9==504 and 2**9==512 and 2**65//512==2**56
    # The best single XOR chosen from the masks needs odd weight j.
    for d,m,last,ceiling in [(8,20,3,Q('.76725')),(64,133,15,Q('.517789'))]:
        left=1<<d
        total=0
        for j in range(1,m+1,2):
            use=min(left,comb(m,j))
            left-=use
            total+=use*RHO**j
            if not left:
                break
        upper=(1+total/(1<<d))/2
        assert j==last and upper<=ceiling
        print('Single-XOR upper bound at',d,m,float(upper))


if __name__=='__main__':
    check_graph()
    check_reuse()
    check_offsets()
    check_parity()
    print('All noise checks passed.')

