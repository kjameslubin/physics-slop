# Can making every practice problem easier make the whole skill harder to learn?

*16 December 2026 · [Selection](SELECTION.md) · [Practice](PRACTICE.md) · [Guide](INDEX.md)*

**Yes. Adding one valid solution to each local problem can make the required practice grow exponentially.** The old answers remain valid. The final task and the learner's memory are unchanged.

Take 96 components with four possible settings each. Connect them in 32 separate triangles. The learner can test any of the 96 connected pairs, or submit a complete configuration. Each test gives one pass or fail. Give it 1,440 trials, no initial hint, and enough working memory to store the solution. A fresh exam asks for the full configuration with probability one half, and a uniform local pair otherwise. The practice and exam rules agree within each environment.

| Local tests | Acceptable answers per pair | Full configuration success | Mean exam score |
|---|---:|---:|---:|
| Require the exact pair | 1 of 16 | 100% attainable | 100% attainable |
| Allow a common substitution throughout each triangle | 2 of 16 | At most 0.000034% | At most 50.000017% |
| Allow a different substitution on one edge of each triangle | 2 of 16 | 100% attainable | 100% attainable |

A random local answer is twice as likely to pass in either of the last two systems. Every old correct answer still works in both. All three have the same final solution and the same graph. The last two have the same number of passing answers on every local problem. What varies is whether one test can resolve a distinction that another test ignores.

## The experiment

Each vertex $i$ has a hidden setting $x_i$, drawn independently and uniformly from $\{A,B,C,D\}$. Think of these as four conventions used by components of a larger system. The integrated test accepts exactly the tuple of all true settings. The strict local test on edge $ij$ accepts exactly $(x_i,x_j)$.

For a relaxed edge $e$, choose a public substitution from the following three permutations. Parentheses indicate exchanges.

$$
s_1=(A\,B)(C\,D),\qquad
s_2=(A\,C)(B\,D),\qquad
s_3=(A\,D)(B\,C).
$$

The relaxed test accepts precisely the two pairs

$$
(x_i,x_j),\qquad (s_e(x_i),s_e(x_j)).
$$

A local check can accept two implementations that agree with one another even though one violates an external convention required by the full system. This is a deliberate distinction between the local contract and the full contract.

In the second row of the table, give all three edges of each triangle the same substitution. In the third row, use one substitution twice and a different one on the third edge. The teacher and learner know the rules, including which substitution each edge uses. Guessing the correct settings is the learning problem.

## A complete description of the remaining difficulty

Use any finite undirected graph without isolated vertices. Allow both strict and relaxed edges. Call a connected component ambiguous if **every** edge is relaxed and **all** its substitutions are the same. Write $c$ for the number of ambiguous components.

**Theorem.** After seeing the complete pass/fail table of every local test, precisely $2^c$ equally likely worlds remain. Even if those tables are free, an arbitrary $G$-bit inheritance about the world and $t$ adaptive whole-system trials give optimal probability of a correct final configuration

$$
\boxed{P^*_{\rm full}(G,t)=\min\{1,\;2^G(t+1)2^{-c}\}.}
$$

With a single budget of $T$ trials including local tests, the expression with $t=T$ is an upper bound. With $T\ge15|E|$ the expression with $t=T-15|E|$ is attainable.

**Proof.** A strict edge identifies both endpoints. A relaxed edge presents a choice between the original and substituted pair. Two worlds give the same local table exactly when both endpoints stay unchanged or both change according to the edge substitution. Every substitution has no fixed point. The choice of changing propagates across a connected component.

If a strict edge occurs anywhere, no change is possible. If two incident substitutions differ, they send a vertex's value to different alternatives, so again no change is possible. In a connected component with differing substitutions there must be such an incident pair. Conversely, when every edge uses the same substitution, changing all vertices by that substitution preserves all local tables. These choices are independent across components. Uniformity of the original draw makes all consistent worlds equally likely.

Fix the local tables and the learner's random tapes. For each possible message, follow the path on which every full trial fails. Local feedback is already determined. At most $t$ entire worlds can give a first full success along this path. At most one more can be the correct final guess. Sum over messages. For achievability, order the $2^c$ candidates by a public rule and partition as many as possible into $2^G$ bins of size at most $t+1$. The teacher names a bin. Try its first $t$ candidates or stop sooner on success. Guess the last candidate if necessary. Any uncovered worlds can be assigned an arbitrary message. Testing 15 of the 16 possible pairs determines each complete local table because its number of acceptable answers is public. ∎

In the 32-triangle example, $c=32$ in the middle row and zero in the other two. Even if all 1,440 trials could be used on full configurations after learning the local tables for free, the middle row has success at most $1441/2^{32}$. A local exam can always be passed once the tables are known. More generally, with $c$ triangles of the ambiguous kind, the strict and mixed designs cost at most $45c$ trials to solve exactly, whereas the uniform relaxed design needs at least $0.9\cdot 2^c-1$ trials for 90% full success with no hint.

## How much is a different check worth?

With all local tables known, $c$ inherited bits suffice for perfect completion with zero further trials. There is another option. For each ambiguous component let the learner use one different substitution on one of its existing edges. Submit either candidate pair from the original table. It passes the new check precisely when it is the true pair. Thus $c$ carefully chosen binary tests replace $c$ inherited bits. Each saves one unresolved choice. With fewer than $c$ arbitrary new binary verdicts and no other evidence, exact recovery in every world is impossible by counting transcripts.

The ambiguity also changes the interpretation of self-generated practice. Once the learner knows a passing local implementation, further successes under that same local convention can be entirely uninformative about integration. A test that treats the two implementations differently is more useful, even if it rejects an otherwise successful candidate.

## Where this explanation fails

If the full task accepts every combination of locally equivalent implementations, the ambiguity costs nothing. If a full trial names a failing component, the learner can correct one affected component group at a time. The exponential term comes from having to test all unresolved choices together through a single verdict. An external specification distinguishing the alternatives is necessary for the full task itself to make sense.

This is a model of ambiguity in reusable components. It does not imply that permissive specifications generally reduce learnability. The connection to [composable options in reinforcement learning](https://ijcai.org/proceedings/2021/298) is the need to check compatibility when combining independently successful skills. The counting argument here uses finite exact contracts.

Run `python3 -B check_composition.py` to enumerate small worlds, compare complete local tables, and check that one different test resolves each remaining choice.
