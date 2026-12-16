"""Joint storage and discovery checks. Run python3 -B check_joint.py."""
from collections import Counter, defaultdict
from fractions import Fraction as F
from itertools import combinations
from math import comb, factorial, log2, isqrt
from random import Random
from check_discovery import bounds
from check_reuse import upper_accuracy

# Parity-check columns. Only the certificates matter, not how they were found.
COLUMNS = {
    32: [2879,1948,4010,3456,1961,802,827,1557,3775,1349,2137,1588,2812,
         3378,2273,1967,1596,3165,3024,145,3784,202,2997,758,1464,2473,
         1252,617,823,3667,1702,2841],
    29: [421,214,152,489,419,279,122,432,464,401,356,106,28,324,360,295,
         312,126,359,207,471,107,323,482,163,366,298,329,440],
    26: [6,45,35,10,60,28,4,38,12,13,42,11,5,18,50,62,26,40,59,56,54,3,25,63,41,36],
    23: list(range(1,8)) + [0]*16,
}
EXPECTED = {32:[1,32,496,3032,535], 29:[1,29,357,125], 26:[1,26,37], 23:[1,7]}


def syndrome(x, cols):
    ans = 0
    while x:
        bit = x & -x
        ans ^= cols[bit.bit_length()-1]
        x ^= bit
    return ans


class Code:
    def __init__(self, cols):
        self.cols = cols
        n = len(cols)
        assert n > 20 and max(cols) < 1 << (n-20)
        # Choose parity positions and compute the inverse on that basis.
        self.inverse = {0:0}
        self.free = []
        for j,c in enumerate(cols):
            if c in self.inverse:
                self.free.append(j)
            else:
                self.inverse.update({s^c:x^(1<<j) for s,x in self.inverse.items()})
        assert len(self.free) == 20 and len(self.inverse) == 1 << (n-20)
        self.leader = {}
        for weight in range(5):
            for pos in combinations(range(n),weight):
                x = sum(1 << j for j in pos)
                self.leader.setdefault(syndrome(x,cols),x)
            if len(self.leader) == len(self.inverse):
                break
        assert self.leader.keys() == self.inverse.keys()
        hist = Counter(x.bit_count() for x in self.leader.values())
        assert [hist[i] for i in range(max(hist)+1)] == EXPECTED[n]
        self.loss = F(sum(k*v for k,v in hist.items()),len(self.leader))
        # Check every syndrome. Adding a codeword preserves the chosen error.
        for s,e in self.leader.items():
            for high in (0, 0xABCDE, (1<<20)-1):
                x = self.unpack_free(high)
                x ^= self.inverse[syndrome(x,cols)^s]
                assert x ^ self.decode(self.encode(x)) == e

    def unpack_free(self,msg):
        return sum(((msg>>i)&1)<<j for i,j in enumerate(self.free))

    def encode(self,x):
        word = x ^ self.leader[syndrome(x,self.cols)]
        return sum(((word>>j)&1)<<i for i,j in enumerate(self.free))

    def decode(self,msg):
        word = self.unpack_free(msg)
        return word ^ self.inverse[syndrome(word,self.cols)]


def occupancy(groups,m):
    # Count assignments of groups to m-bit signatures by occupied bucket count.
    alphabet = 1<<m
    hist = {0:1}
    for _ in range(groups):
        new = Counter()
        for occupied,ways in hist.items():
            new[occupied] += ways*occupied
            new[occupied+1] += ways*(alphabet-occupied)
        hist = new
    assert sum(hist.values()) == alphabet**groups
    return {groups-d:F(v,alphabet**groups) for d,v in hist.items() if v}


def guarantee(m,codes):
    err = F(0)
    for k,mass in occupancy(32,m).items():
        length = max(0,32-3*k)
        loss = codes[length].loss if length > 20 else F(0)
        err += mass*(loss+F(32-length,2))
    return 1-err/32


def bucket_counts(groups,m):
    # (distinct signatures, singleton signatures) after each independent draw.
    a = 1 << m
    counts = {(0,0):1}
    for i in range(groups):
        new = Counter()
        for (d,s),v in counts.items():
            if a>d:
                new[d+1,s+1] += v*(a-d)
            if s:
                new[d,s-1] += v*s
            if d>s:
                new[d,s] += v*(d-s)
        counts = new
    marginal = Counter()
    for (d,s),v in counts.items():
        assert s >= groups-2*(groups-d)
        marginal[groups-d] += F(v,a**groups)
    assert marginal == occupancy(groups,m)
    return counts


def singleton_dist(groups,m):
    singles = Counter()
    for (d,s),v in bucket_counts(groups,m).items():
        singles[s] += F(v, (1 << m)**groups)
    return singles


def run_dist(n,s):
    # Runs of nonsingleton positions in a uniformly marked labeled cycle.
    if s in (0,n):
        return {0:F(1)}
    out = {r:F(n*comb(s-1,r-1)*comb(n-s-1,r-1),r*comb(n,s))
           for r in range(1,min(s,n-s)+1)}
    assert sum(out.values()) == 1
    return out


def check_runs():
    from itertools import product
    for n in range(2,11):
        counts = Counter()
        for marks in product(range(2), repeat=n):
            runs = sum(marks[j] and not marks[j-1] for j in range(n))
            counts[sum(marks),runs] += 1
        for s in range(n+1):
            for r,p in run_dist(n,s).items():
                assert counts[s,r] == p*comb(n,s)
    # Also check the route-count inequality on all ternary signature cycles.
    for n in range(2,9):
        for sig in product(range(3),repeat=n):
            hist = Counter(sig)
            single = [hist[v] == 1 for v in sig]
            s = sum(single)
            r = sum(single[j] and not single[j-1] for j in range(n))
            matches = {sig[j-1] for j in range(n) if single[j]}
            assert len(matches) <= s-r+min(r,len(hist)-s)


def route_ceiling(m):
    # Allow any 20-bit encoder on one matched parity per retained bucket.
    loss = [F(32-s,2) + (s*(1-upper_accuracy(s,20)) if s else 0)
            for s in range(33)]
    assert all(x >= y for x,y in zip(loss,loss[1:]))
    total = F(0)
    for (d,s),count in bucket_counts(32,m).items():
        for r,p in run_dist(32,s).items():
            total += count*p*loss[s-r+min(r,d-s)]
    return 1-total/(32*(1<<m)**32)


def ceiling(m):
    singles = singleton_dist(32,m)
    loss = F(0)
    for s,p in singles.items():
        local = s*(1-upper_accuracy(s,20)) if s else F(0)
        loss += p*(F(32-s,2)+local)
    # Round the square-root error bonus up in rational arithmetic.
    scale = 10**18
    bonus = F(31,2)*F(1+isqrt(((1<<m)*scale**2)//comb(63,32)),scale)
    assert (2*bonus/31)**2 >= F(1<<m,comb(63,32))
    return 1-loss/32+bonus


def check_small_collision():
    # Two indistinguishable groups. Check uniform fresh-input bias for every
    # assignment of two training bits to six fields. Each group has size two.
    from itertools import product
    for source,other in ((0,1),(0,2)):
        dest = (source-1)%3
        base = [frozenset([2*i,2*i+1]) for i in range(3)]
        query = min(base[dest])
        union = base[source]|base[other]
        candidates = [frozenset(a) for a in combinations(union,2) if query not in a]
        assert len(candidates)==(3 if dest==other else 6)
        for train in product(range(4), repeat=6):
            transcripts = defaultdict(list)
            for a in candidates:
                groups = base[:]
                groups[source],groups[other] = a,union-a
                f = [parity(groups[(i+1)%3],train) for i in range(3)]
                if f[source]!=f[other]:
                    continue
                transcript = tuple(f[i] for v in range(6) for i in range(3) if v in groups[i])
                transcripts[transcript].append(sum(1<<i for i in a))
            assert len(transcripts) <= 4
            bias_sum = 0
            for masks in transcripts.values():
                bias_sum += sum(abs(sum((-1)**((x & a).bit_count()) for a in masks)) for x in range(64))
            assert bias_sum**2 <= 64**2 * 4 * len(candidates)


def parity(fields,columns):
    x = 0
    for i in fields:
        x ^= columns[i]
    return x


def learn(inputs,outputs):
    # Use only the labeled training projects. Each column packs m training bits.
    buckets = defaultdict(list)
    for i,(x,y) in enumerate(zip(inputs,outputs)):
        buckets[x^y].append(i)
    length = max(0,32-3*(32-len(buckets)))
    available = {}
    for fields in buckets.values():
        if len(fields) == 32:
            available.setdefault(parity(fields,inputs),fields)
    assert len(available) >= length
    routes = [-1]*1024
    sources = []
    for i,(signature,source) in enumerate(sorted(available.items())[:length]):
        sources.append(source)
        for field in buckets[signature]:
            routes[field] = i
    return routes,sources


def summarize(x,sources,codes):
    # x is a bit array. Once this returns, the decoder only has the message.
    checks = sum(parity(group,x)<<i for i,group in enumerate(sources))
    return codes[len(sources)].encode(checks) if len(sources)>20 else checks


def answer(field,read,routes,decoded):
    j = routes[field]
    # A fixed zero prediction for an unknown check has the same mean as a guess.
    return read(field) ^ (0 if j<0 else (decoded>>j)&1)


def trial(m,rng,codes):
    ids = list(range(1024))
    rng.shuffle(ids)
    groups = [ids[i:i+32] for i in range(0,1024,32)]
    truth = {j:groups[(g+1)%32] for g,group in enumerate(groups) for j in group}
    train = [rng.getrandbits(m) for _ in ids]
    out = [train[j]^parity(truth[j],train) for j in range(1024)]
    routes,sources = learn(train,out)
    length = len(sources)
    # One complete destination per selected check has the correct routing.
    assert sum(j>=0 and set(sources[j])==set(truth[i])
               for i,j in enumerate(routes)) == 32*length
    x = [rng.getrandbits(1) for _ in ids]
    msg = summarize(x,sources,codes)
    assert 0 <= msg < 1<<20
    decoded = codes[length].decode(msg) if length>20 else msg
    correct = 0
    for g,group in enumerate(groups):
        p = parity(groups[(g+1)%32],x)
        for i in group:
            reads = []
            def read(j):
                reads.append(j)
                return x[j]
            pred = answer(i,read,routes,decoded)
            assert reads == [i]
            correct += pred == (p^x[i])
    return correct/1024


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError("Enable Python assertions")
    codes = {n:Code(cols) for n,cols in COLUMNS.items()}
    for n,code in codes.items():
        print(n, EXPECTED[n], "mean errors", code.loss)
    goal = F(9,10)
    assert upper_accuracy(2,1) < goal and upper_accuracy(32,19) < goal
    assert bounds(169)[0] < goal <= bounds(170)[1]
    for m in (8,9,10,11,12):
        p = guarantee(m,codes)
        print(f'{m:2d} projects with deliberately limited routing: {float(p):.10%}')
        assert (p >= goal) == (m>=11)
    check_small_collision()
    print("Small collision bound exhausted for two adjacent and nonadjacent roles")
    for m in (8,9,10,11):
        print(f"{m} project ceiling at 20 bits: {float(ceiling(m)):.10%}")
    assert ceiling(9) < goal < ceiling(10)
    check_runs()
    restricted = route_ceiling(10)
    print(f'10 project ceiling with one matched source per bucket: {float(restricted):.10%}')
    assert guarantee(10,codes) <= restricted < F(89948,100000) < goal
    M = comb(512,32)
    assert (1<<168)*25 < 16*M <= (1<<169)*25
    print('Chosen inputs require at least 169 projects')
    print('Exact-law log2 counts:',log2(comb(1024,512)//2*M**2),
          log2(factorial(1024)//(factorial(32)**32*32)))
    rng = Random(4299)
    for m in (4,8,10,11):
        count = 1000
        score = sum(trial(m,rng,codes) for _ in range(count))/count
        print(f'{m:2d} projects, mean of {count} fresh worlds: {score:.6%}')
        assert abs(score - float(guarantee(m,codes))) < .012
