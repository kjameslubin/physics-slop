# How many random examples reveal the hidden arithmetic?

*16 December 2026 · Random discovery in the [three-alphabet experiment](LANGUAGE.md)*

Suppose a learner can observe random correct examples and cannot choose the next experiment. For the hidden operations in [Language](LANGUAGE.md), the sample count for exact recovery changes from roughly $3n$ chosen examples to roughly $n\ln n$ random ones. The change has a precise limit. Near the transition almost all of the remaining ambiguity comes from symbols the learner has **never seen**.

The procedure works without trying the possible arithmetic types one at a time. It solves equations on the observed symbols. Enough equations force the coordinates to respect the hidden operation.

## Model and theorem

Let $n=2^d$ tend to infinity. Fix any product $K$ of cyclic groups of orders powers of two with total order $n$. Independently and uniformly permute the names of the left, right and result symbols. The learner sees independent triples $(a,b,T(a,b))$ for uniform inputs $a,b$. The three dictionaries and the block sizes of the arithmetic are hidden. The goal here is **exact recovery of the whole operation**.

Let $m=\lfloor n(\ln n+c)\rfloor$ for fixed real $c$, and $\lambda=e^{-c}$. The optimal probability of exact recovery tends to
$$
\boxed{\left[e^{-\lambda}\sum_{j=0}^{\infty}
\frac{\lambda^j}{(j!)^2}\right]^3.}
$$
The upper bound permits knowledge of the type of $K$. A single polynomial-time learner attains the limit without that knowledge. The bound is uniform in the types. Random relabeling matters when guessing among names with no observations.

| $c$ | −1 | 0 | 1 | 2 | 3 |
|---|---:|---:|---:|---:|---:|
| Limiting success | 6.95% | 58.98% | 91.62% | 98.71% | 99.82% |

Thus for every fixed $\epsilon>0$ the probability tends to zero below $(1-\epsilon)n\ln n$ samples and to one above $(1+\epsilon)n\ln n$, by monotonicity and the limits as $c$ goes to either extreme. The displayed numbers are asymptotic. The separate reduction from a learning target to exact recovery in Language used the particular alphabet size 256.

## The learner

Use the ring $R=\mathbb Z/n\mathbb Z$. Give every symbol in each of the three roles its own unknown. One triple imposes one equation
$$
f(a)+g(b)=h(T(a,b))\pmod n.
$$
There are $3n$ scalar unknowns. Solve this system for a generating set of all solutions. For every symbol, collect its values across these generators as its signature. Equality of two linear expressions in signatures means equality under every solution.

To analyze the equations, temporarily write all three alphabets in the true group coordinates. A full solution obeys
$$
f(x)+g(y)=h(x+y)\quad\text{for all }x,y\in K.
$$
Putting either variable at zero shows that full solutions are precisely
$$
f(x)=u+\phi(x),\qquad g(y)=v+\phi(y),\qquad
h(z)=u+v+\phi(z),
$$
where $u,v\in R$ and $\phi:K\to R$ is additive. There are $n$ such homomorphisms. A cyclic factor of order $2^b$ has $2^b$ choices for the image of its generator. These maps also separate any two distinct group elements, since projecting onto a differing coordinate and embedding it into $R$ suffices.

The crucial fact proved below is that, with probability tending to one, **every solution on observed symbols agrees there with a full solution**. Unobserved symbols remain free.

### A certificate that can be checked on one sample

If more than half the symbols in each role are observed, full solutions restrict injectively to the observed symbols. Indeed differences of a set larger than half a group cover the entire group. These differences identify $\phi$ and a single value in each input role then fixes the shifts.

If $z$ symbols in total were never observed, the number of solutions is at least $n^{3+z}$. Equality certifies the crucial fact for the particular sample, given the model assumptions. Full solutions with arbitrary replacements on unseen symbols already give exactly this many. A bigger kernel means this certificate is inconclusive.

### Decode from signatures

On the observed sets, the signatures take the form $u+\Phi(x),v+\Phi(y),u+v+\Phi(z)$ with the same injective additive map $\Phi$. Its injectivity follows because the solution set includes the separating homomorphisms. Differences of observed left signatures recover the whole subgroup $\Phi(K)$. Adding that subgroup to one signature in each role gives the complete set of signatures for that role. Only their assignment to the missing names remains.

Assign unused signatures uniformly to unobserved names separately in each role. Add input signatures to find the output. With $z_A,z_B,z_C$ names missing, the chance to recover the exact table conditional on certification is
$$
1/(z_A!\,z_B!\,z_C!).
$$
No estimator can do better given the missing sets and the other dictionary entries. Unobserved names can be freely permuted without changing the data. These permutations give distinct tables when more than half of each role was seen. In fact, two equivalent dictionary descriptions would have to differ by a common isomorphism and two shifts, as shown in [Language](LANGUAGE.md#3-count-genuinely-different-operations). Fixing more than half of the symbols forces the isomorphism and shifts to be trivial.

Modular elimination is polynomial. Use an odd entry as a pivot whenever possible, solve for that coordinate and eliminate it. When all remaining entries are even, divide both the equations and the modulus by two. Keep the free high bits introduced by this step. Back substitution gives a generating set. A pivot at modulus $2^k$ fixes $k$ bits once later variables are specified. This gives the kernel size as well. The learner can use a quadratic-size array of coefficients while solving. No minimum temporary space is claimed.

## Why the random equations suffice

The proof has two parts. A function that violates very few addition equations is close to a full solution. Random samples then eliminate even small deviations on symbols that actually occur. We use all logarithms in this section in base $e$.

### 1. Stability of the addition relation

This argument works for any abelian target group. Suppose $f(x)+g(y)=h(x+y)$ fails on fraction $p<1/40$ of uniform pairs. For a fixed $a$, compare the equations at $(x+a,y)$ and $(x,y+a)$. The independent random differences $f(x+a)-f(x)$ and $g(y+a)-g(y)$ agree with probability at least $1-2p$. Each has a most common value of mass at least $1-2p$. The two values must agree, since distinct modes would give agreement at most $4p$. Call the common value $\phi(a)$.

For fixed $a,b$, the differences at steps $a$ from $x$, $b$ from $x+a$ and $a+b$ from $x$ are all at their modes for some $x$ because $6p<1$. Adding the first two gives $\phi(a+b)=\phi(a)+\phi(b)$. Therefore $\phi$ is a homomorphism.

Averaging the difference test over $a$, two independent values of $f-\phi$ agree with probability at least $1-2p$. Its modal value $u$ therefore covers at least that fraction. The same holds for $g-\phi$ with a value $v$. Using the original equation, $h-\phi$ equals $u+v$ except on a fraction at most $5p$. In total the three functions differ from one full solution at fewer than $9n/40<n/4$ positions.

### 2. A small change on observed symbols must be exposed

Fix a set of $k$ positions among the $3n$ symbols, $1\le k\le n/4$. If a solution differs from a full one exactly there, no sample can hit the set in exactly one position. If every changed position was observed then at least one sample must hit two or more.

By uniform marginals and pairwise independence across roles, a sample's hit count $X$ satisfies $\mathbb E X=k/n$ and $\mathbb E X(X-1)\le k^2/n^2$. Hence its probability of exactly one hit is at least $(k/n)(1-k/n)$, and that of two or more is at most $k^2/(2n^2)$. A union bound over sets and a witness for a multiple hit bounds the probability of any such obstruction by
$$
\sum_{1\le k\le n/4}\binom{3n}{k}
\frac{mk^2}{2n^2}\exp\left[-(m-1)\frac{k}{n}(1-k/n)\right]=o(1).
$$
For $k\le n/\ln n$, the binomial coefficient times the exponential is bounded by $(C_c/k)^k$ for a constant depending only on $c$, using $\binom{3n}k\le(3en/k)^k$. The remaining factor is $O(k^2\ln n/n)$ and the weighted series converges. Above that split, the binomial coefficient is at most $(3e\ln n)^k$ while the exponential is at most $(C'_c n^{-3/4})^k$. Even the polynomial prefactor cannot prevent convergence to zero. This argument uses only the changed positions, so it holds for every modulus at once.

### 3. Raise the modulus one bit at a time

A direct count of all functions into $R$ would be too large. Instead suppose the crucial fact fails and take the **first** modulus $2^j$ at which it fails. Modulo one it always holds. Reducing a bad solution modulo $2^{j-1}$ therefore gives a full solution on the observed symbols. Change the low bits at unobserved positions to agree there too. This preserves all sampled equations and preserves the failure on the observed set.

For each $j$ there are at most $n^3$ full solutions into the smaller ring, by the same generator count. Each has at most $2^{3n}$ possible one-bit lifts. This is a fixed set of candidates independent of the samples. Candidates that violate at least $1/40$ of the complete equations survive with total probability at most
$$
d\,n^3\,2^{3n}(1-1/40)^m=o(1).
$$
All other candidates agree with a full solution except at fewer than $n/4$ positions by Step 1. Restore the values of that full solution at every missing position. A bad candidate would now give the obstruction ruled out by Step 2. This completes the proof.

## The limiting success probability

For fixed nonnegative integers $i,j,k$, prescribe that many absent symbols in the three roles. One sample avoids all of them with probability $1-(i+j+k)/n+O_{i,j,k}(n^{-2})$, by pairwise independence. Raising to $m$ and multiplying by the number of ordered choices $(n)_i(n)_j(n)_k$ gives the joint falling factorial moment of the missing counts. It tends to $\lambda^{i+j+k}$ with $\lambda=e^{-c}$. These are the factorial moments of three independent Poisson variables. The moment argument applies because each fixed higher moment is bounded and the limiting Poisson law has finite exponential moments.

With probability tending to one each role has more than half its symbols and the certificate holds. The conditional success expression is bounded by one. Averaging it over the limiting counts gives the cube of $\mathbb E[1/Z!]$ for $Z$ Poisson with mean $\lambda$, proving the formula. Missing one name costs nothing because the last unused signature is forced.

## Checks

Run `python3 -B check_passive.py`. It enumerates all subsamples of a two-symbol table and checks modular kernels on four-symbol tables, including one case in which the certificate correctly declines to certify. With 2,048 seeded random examples for each of $(8)$, $(1,1,1,1,1,1,1,1)$ and $(1,2,5)$, the learner recovered all 65,536 entries in each case. The script verifies the kernel size and the actual table. These are three finite checks. They do not estimate the recovery probability at 256 symbols or establish novelty.
