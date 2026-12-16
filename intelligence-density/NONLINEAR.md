# Can nonlinear memory beat parity storage with two reads?

*16 December 2026 · Fixed error in [Rule reads](RULE_READS.md#fixed-error-for-one-convention-and-two-reads)*

**Yes.** With one learned convention at 90% accuracy, the minimum leading storage rate $B/n$ for two adaptive bit reads satisfies
$$
\sqrt{32/25}=1.1313708\ldots\ \le\ \text{rate}\ \le\ 1.3164895 .
$$
The leading rate for parity storage is $2-\sqrt{0.4}=1.3675444\ldots$. The exact nonlinear optimum is open here.

Take independent fair signs $X_1,\ldots,X_n,S$. Query $ij$ asks for $Y_{ij}=S X_i X_j$. The encoder sees all signs. The query is a uniform distinct pair. The decoder has no learned state outside the array. Correlation $\beta$ is twice accuracy minus one.

## Upper bound from majority groups

Give half the items their exact raw sign and half their exact adjusted sign $S X_i$. Within each half give items a second representation of the opposite type. For odd $k$ store one majority bit per group of $k$ of these opposite signs. Allow $k=1$ for a second exact sign and $k=\infty$ for no second sign. Use the same fractions of each size in both halves. The size assignment is fixed in advance. Relative signs suffice because a global reversal reverses every stored sign.

A majority of $k$ fair signs has correlation $\rho_k=\binom{k-1}{(k-1)/2}/2^{k-1}$ with any member. The other $k-1$ signs tie precisely when that member determines the result. Write $\rho_\infty=0$.

* For two items in different halves read both exact signs and multiply.
* For two items in the same half read the more reliable opposite representation at one endpoint and the exact sign at the other. Guess if neither opposite representation exists. The exact sign cancels when comparing to the truth, even if the items belong to the same group.

Take a finite increasing list $1=k_0<\dots<k_l=\infty$. Write $x_i=1/k_i$, $e_i=1-\rho_{k_i}$ and $u_i=\Pr(K>k_i)$ for the tail of the size assigned to a random item. Put $a_i=x_i-x_{i+1}$ and $b_i=e_{i+1}-e_i$ for $i<l$.

The limiting storage rate and accuracy are
$$
B/n=2-\sum_{i<l}a_i u_i+o(1),\qquad
P=1-\tfrac14\sum_{i<l} b_i u_i^2+o(1).
$$
Indeed the worse side of a pair does not matter. The minimum of the two correlation losses exceeds $e_i$ with probability $u_i^2$ when sampling with replacement. Only half of pairs require the second representation. Going from correlation to accuracy gives the other factor of two. Rounding each group count and sampling without replacement cost $o(1)$ at fixed list length.

For $P=0.9$ the squared sum budget is $0.4$. Cauchy–Schwarz gives the largest saving as $\sqrt{0.4 A}$ with $A=\sum a_i^2/b_i$, provided the proposed tails
$$
u_i=\sqrt{0.4/A}\,a_i/b_i
$$
decrease from at most one. The ratios $a_i/b_i$ decrease for successive odd sizes. Indeed $\rho_{k+2}=k\rho_k/(k+1)$, and the slope between $k$ and $k+2$ equals $2(k+1)/(k(k+2)\rho_k)$. Its successor is smaller by a factor $(k+3)/(k+4)$. The final slope to infinity is $1/(k\rho_k)$, smaller than the preceding slope. The finite checks verify the initial tail and the shorter lists directly. A vanishing reduction of the tails can absorb rounding losses.

| Finite sizes allowed, plus no second sign | Achievable bits per item |
|---|---:|
| 1, 3 | 1.33333333… |
| 1, 7 | 1.32651599… |
| 1, 3, 5, 7 | 1.32216163… |
| All odd through 31 | 1.31714448… |
| All odd through 255 | 1.31648946… |

## Lower bound for arbitrary memory and adaptive reads

Write $Q=\binom n2$ and include the constant $+1$ among $V=B+1$ stored sign functions. Assume $B=O(n)$ since larger orders already satisfy the bound. Fix all independent coins. Each adaptive prediction has the form
$$
\tfrac12(G_++G_-)+\tfrac12 F(G_+-G_-)
$$
for a first sign $F$ and two signed second signs or constants $G_\pm$. For each query $q$ let $c_q$ be the largest absolute correlation of its target with any product of two available functions.

The second term contributes at most $c_q$ to correlation. The first contributes at most the largest absolute correlation with a single sign. The sum over targets of the squares of these single-sign maxima is at most $V$ by orthogonality. Thus
$$
\beta\le Q^{-1}\sum_q c_q+\sqrt{V/Q}.
$$
This step retains both branches. It incurs no constant factor loss.

**Charge only correlation above $\lambda=4/9$.** For each $q$ with $c_q>\lambda$ select a maximizing product. Make its two functions the endpoints of an edge. Loops have zero correlation. Give an edge weight equal to the sum of $c_q-\lambda$ over targets assigned there. A single target gives at most $5/9$. An edge with two or more targets gives at most $2/9$.

To see the latter, orient the $k$ target signs to make each correlation positive. Their sum has second moment $k$. The total correlation is at most its expected absolute value. For $k=2,3$ that value is respectively $1,3/2$ by the second moment and the possible absolute sums. For $k\ge4$ use $\sqrt{k}$. Subtracting $4k/9$ gives at most $2/9$ in each case, since $\sqrt k-4k/9$ decreases for $k\ge4$.

**Every triangle constrains the correlations.** Take one assigned target from each edge of a triangle. Orient the products so their agreements with the targets are positive on average. The three memory products multiply to a constant. The three targets multiply to a fair sign because the shared convention occurs three times. Thus the product of the three agreement signs is fair. When positive their sum is at most three. When negative their sum is at most one. The three chosen correlations consequently sum to at most two.

**Removal argument.** Select the largest remaining individual correlation $z$, on edge $ab$. For any third vertex $v$ the combined weights of $av,bv$ are at most $5/9$.

1. If either edge is empty, this follows from the single-edge bound. If both are multiple, their sum is at most $4/9$.
2. If both are single with correlations $x,y$, then $x+y\le\min(2z,2-z)\le4/3$. Subtract $2\lambda$ to get at most $4/9$.
3. If one is single with correlation $x$ and the other multiple, the latter has a target above $\lambda$. Hence $2x+\lambda\le z+x+\lambda\le2$, giving $x\le7/9$. The single edge contributes at most $3/9$ and the multiple edge at most $2/9$.

Delete $a,b$ and their edges. With $v'$ current vertices this removes weight at most $(5/9)(v'-1)$. Iterating leaves total original weight at most $(5/9)\lfloor V^2/4\rfloor$. Therefore
$$
\beta\le \frac49+\frac{5\lfloor V^2/4\rfloor}{9Q}+\sqrt{V/Q}.
$$
At $\beta=0.8$ this gives $B/n\ge\sqrt{32/25}-o(1)$. The inequality holds for every fixing of coins, so it also bounds randomized schemes.

Run `python3 -B check_nonlinear.py` to check the majority scores, the tail probabilities, the storage rates and the local inequalities on finite instances. The proof supplies the asymptotic bounds.
