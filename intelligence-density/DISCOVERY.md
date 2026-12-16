# The smaller summary can take more examples to learn

Consider the [two 1,024-field workloads](REUSE.md). Each answer combines a field with the parity of a hidden group of 32 other fields. In the first workload two checks each serve half the questions. In the second, 32 groups form a cycle and each group uses its successor's check.

Draw one uniform random permutation of the fields. Use it for the inputs and outputs of **every** project. The learner knows which workload it faces. It must learn which fields go together. Every training project supplies a new independent uniform input and **all 1,024 correct answers**. The test uses a fresh project and a uniform question.

| Cost to reach 90% average accuracy | Two shared checks | 32 checks in a cycle |
|---|---:|---:|
| Project summary if the wiring is known, with one raw field read | 2 bits | 20 bits |
| Fully labeled training projects if the wiring is hidden | **Exactly 170** | **At most 8** |

These are separate experiments. The second allows free computation, storage and input access. Its upper bounds can also use a summary of 2 or 32 bits respectively and one raw read after preprocessing. The routing learned across projects is a separate cost. The first row does not assert that eight examples suffice to learn a 20-bit code.

**Why the order reverses.** Compare every correct answer with its own input field. This reveals whether the check flipped the field. In the cycle, the fields that always flip together are precisely the groups whose parities we need, apart from chance matches. With two checks we can quickly identify two sets of 512 fields. But this still leaves us looking for 32 special fields inside each set. More reuse made some internal structure harder to see.

## Eight projects suffice for the cycle

For each field record its eight observed flips as an eight-bit string. All members of a group have the same string. The 32 groups' strings are independent and uniform because each uses a different group's parity.

1. Collect fields with identical strings. Any collection of size 32 is an entire true group. Ignore larger collections.
2. For each recovered group compute the string of its own eight input parities.
3. For a question, find recovered groups whose input parity string equals the question's flip string. Choose uniformly among matches. Use the chosen group's parity on the new project. If there is no match, guess the check.

The true source group is missing only if its own flip string collided with another group's. This has probability at most $31/256$. If it is missing, even a wrong source gives 50% accuracy on a fresh project. The expected number of false matching groups is at most $31/256$, since each other group's input parity string matches with probability $1/256$. When the true source is present with $k$ false matches, the error is $k/[2(k+1)]$, at most $k/4$. Thus accuracy is at least

$$
1-\frac{31}{2\cdot256}-\frac{31}{4\cdot256}=90.91796875\%.
$$

A choice can be made once per distinct flip string before seeing the new question. There are at most 32 such strings. This method finds useful parts of the wiring without having to recover the entire permutation.

## Why 169 projects cannot suffice for two checks

Give the learner the two sets of 512 fields for free. Each set uses the parity of a uniform 32-subset of the **other** set. The two subsets are independent. All 512 labels in a set provide only one check bit per project after the inputs are known. For either check there are

$$
M=\binom{512}{32}\approx 7.028\times10^{50}
$$

possible subsets. Let $F$ count the false subsets consistent with all $m$ observed parities. Every false subset disagrees with the true one on half the possible inputs. Two different false subsets have distinct nonzero binary difference vectors relative to the truth. They give independent disagreement bits. For $u=2^{-m}$,

$$
a=\mathbb EF=(M-1)u,\qquad b=\mathbb E\binom F2=\binom{M-1}{2}u^2.
$$

The chance of at least one false match is at least $a-b$ by inclusion and exclusion. Given the observations, all surviving candidates are equally likely. If more than one survives, even an oracle that reveals an unordered pair containing the truth and a uniform other survivor leaves the two equally likely. They disagree half the time on fresh inputs. The best possible accuracy on that event is at most 75%.

At $m=169$ the resulting accuracy ceiling is $1-(a-b)/4$, or **87.5462%**. Fewer observations cannot improve the optimum. This bound allows the learner to inspect the entire new project.

## Why 170 projects suffice

First group fields by their flip strings. The two sets are recovered unless their strings coincide, an event of probability $u$. Guess on that event. Otherwise enumerate the consistent 32-subsets of the opposite set. Use the sole survivor if unique. With two survivors break ties fairly. With three take a majority of their new parities. With four or more guess.

With one or two false matches the error is 1/4. For two false matches this follows from the independence of their disagreement bits on a fresh input. With three or more the error is 1/2. If $c=\mathbb E\binom F3$, inclusion and exclusion gives

$$
\Pr(F\ge1)\le a-b+c,\qquad \Pr(F\ge3)\le c.
$$

Counting a possible failure to split the two sets separately, the error is at most $u/2+(a-b+2c)/4$. It remains to control triples, which need not be independent.

**Counting the dependent triples.** For a fixed true subset $A$, three distinct false subsets $B,C,D$ have dependent difference vectors only when $D=A\mathbin{\triangle}B\mathbin{\triangle}C$, where the triangle denotes symmetric difference. In that case the rank is two. Such a triple survives with probability $u^2$ instead of $u^3$.

For the symmetric difference of three 32-subsets to have size 32, the sum of their three pairwise intersection sizes must be at least 32. Hence one intersection has size at least 11. For uniform independent $B,C$ and fixed $A$, the chance of this is at most

$$
\delta=3\binom{32}{11}16^{-11}.
$$

Indeed, a specified set of 11 elements is contained in a uniform 32-subset with probability at most $(32/512)^{11}$. Take a union bound over 11-element choices and three pairs. Each dependent unordered triple gives six ordered choices for $B,C$, with $D$ then fixed. Consequently

$$
c\le\binom{M-1}{3}u^3+\frac{M^2\delta}{6}u^2.
$$

At $m=170$ the right side is less than 0.017263. The accuracy guarantee is **90.1532% or better**. Together the two bounds give the exact threshold of 170.

This is an existence proof. Enumerating all subsets is impractical. A useful next test is to cap training work and compare designed inputs, random inputs and algorithms that solve binary linear equations. Keep full label counts visible. With only one label per project, the eight-project algorithm loses its observations of which fields flip together.

[Training effort](EFFORT.md) gives explicit polynomial-time alternatives for the two-check system and proves the leading sample bound with chosen inputs.

Run `python3 -B check_discovery.py` for exact arithmetic, a small exhaustive check of the dependent-triple count and a seeded simulation of the eight-project learner. These checks do not establish novelty or test a neural model.
