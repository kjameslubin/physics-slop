# Can selecting the best current learner prevent improvement?

*16 December 2026 · [Research guide](INDEX.md) · [Many tasks](PRACTICE.md)*

**Yes, even when the exam never changes.** Give two learners the same 48 inherited bits and the same 131,070 opportunities to practice. Give each enough working memory for the complete solution. Score them on the same two problems before and after practice.

| What the teacher puts in memory | Initial mean score | Mean score after practice |
|---|---:|---:|
| Any encoding that maximizes the initial score | 50.000000012% | At most 50.003052% |
| Three components spread across both problems | 0.000763% | 100% |

The second learner uses its first success to make the second problem cheaper to learn. Its first attempt on either problem almost always fails. The first row allows unlimited computation and every method of compression. A better search algorithm cannot close this gap under the stated feedback rule.

This has a consequence for the [breadth objective](EMERGENCE.md#specify-the-experiment). Maximizing performance separately at each budget can splice together different inheritances. A single learner may be unable to follow the resulting curve.

The table allows extra working memory. [Keeping just 48 bits throughout](#what-if-memory-must-stay-at-48-bits) gives two different answers. The decisive variable is when the learner finds out which problem it must solve.

## Two problems with one shared component

Draw five independent uniform symbols $a,b,c,d,e$, each with $q$ possible values. Think of five implementation choices. Two specifications require the following tuples, in order.

$$
L=(a,b,c),\qquad R=(c,d,e).
$$

A teacher who knows the five values sends one of $K=2^G$ messages. The learner knows the task structure. It can try any complete tuple on either problem. Each trial returns one bit, correct or incorrect. There is a unique correct tuple per problem. No partial credit or explanation is available during practice.

Score a uniformly chosen problem by exact completion. Let $I$ be mean success before practice and $F$ mean success after at most $t$ trials. The initial score is evaluated on a copy. Its verdict is never a free training signal. Both scores use the same message and average over worlds and random choices. The learner may keep the practice results. Five symbol slots plus counters suffice for the constructions. Only the inherited message is limited in the lower bounds.

Set $q=2^{16}$, $K=q^3$, $t=2(q-1)$ for the table.

* **Learn a complete answer.** Store $a,b,c$. The learner gets the left problem right and guesses two missing symbols on the right. An unsuccessful right trial eliminates just one pair. This specific learner can reach $(1+(t+1)/q^2)/2$ for $t<q^2$.
* **Learn how to get two answers.** Store $a,b,d$. Try the $q$ choices for $c$ on the left. Infer the last choice after $q-1$ failures if necessary. Now the right problem tests a single unknown $e$. Another $q-1$ trials suffice. Initially the two success probabilities are $1/q$ and $1/q^2$. The budget counts worst-case trials.

An important control is to store $a,c,d$. This also suffices and permits parallel practice with initial score $1/q$. The two-problem example proves an incentive conflict. [A larger example](PRACTICE.md#when-can-the-learner-practice-in-parallel) proves when learning from earlier successes is indispensable.

## A bound for every possible inherited representation

For every encoder and adaptive learner,

$$
\boxed{I\le \tfrac12+\frac{K}{2q^5},\qquad
I+F\le 1+\frac{K(t+3/2)}{q^5}.}
$$

**Proof.** Fix all random tapes, including one prediction for each possible exam problem at each time. This coupling preserves both means. Let $Z_0,Z_t$ count the number correct out of two. A fixed message can get both correct initially in at most one world. Thus $\Pr(Z_0=2)\le K/q^5$. This proves the first inequality since $Z_0\le1+\mathbf1_{\{Z_0=2\}}$. At $K=q^3$ the complete-answer policy attains it exactly.

Fix one message and one of its initial predictions, say $L$. Consider all worlds in which that prediction is correct. They differ only in the $q^2$ possibilities for $(d,e)$. Run the algorithm on the branch where every trial on $R$ fails. All left feedback is determined. At most $t$ pairs can give a first success on the right. At most one remaining pair can give a correct final right prediction on that branch. We may count worlds that would never have sent this message. This only weakens the bound. Summing over both sides and all messages gives

$$
\Pr(Z_0\ge1,\ Z_t=2)\le 2K(t+1)/q^5 .
$$

For every outcome,

$$
Z_0+Z_t\le 2+\mathbf1_{\{Z_0=2\}}+\mathbf1_{\{Z_0\ge1,\ Z_t=2\}}.
$$

Average and divide by two. The proof allows inference from every failure. It makes no assumption about which symbols the message represents. ∎

For $K=q^3$ and an initial optimum the two inequalities imply $F\le 1/2+(t+1)/q^2$. At the displayed budget, even a learner starting at 49% cannot exceed 51.003052% on average. A learner that ends at 99% must start below 1.003052%.

### The attainable frontier and the price of keeping both options

For $K=q^3$ and $2(q-1)\le t=o(q^2)$, the limiting upper boundary is

$$
F=1-I,\qquad 0\le I\le1/2.
$$

The bound gives necessity. Mix the two policies with public random coins to attain each limiting point in expectation. The endpoints each use one deterministic policy. An average of policies across worlds does not imply every world gets that average.

The separate optima have limits $1/2$ and $1$. No single policy attains both. The smallest possible maximum shortfall from those two optima tends to $1/4$. This follows by adding the two shortfalls, with equality by a half-and-half mixture. It is a quantitative error from reporting the envelope as a learning curve.

### A sharp change caused by the selection rule

Let the objective be $wI+(1-w)F$. One interpretation is a population in which a fraction $w$ of learners must act immediately and the rest get the full practice period. The inheritance must be chosen before the lifetime is known. Both groups face the same problems.

On the limiting frontier this objective is $1-w+(2w-1)I$. For every fixed $w<1/2$, every asymptotically optimal policy must approach $(I,F)=(0,1)$. For every fixed $w>1/2$ it must approach $(1/2,1/2)$. At equality every mixture on the frontier is optimal. Thus moving the immediate share from 49% to 51% can halve the selected learner's eventual performance. The score used for selection varies continuously. The best choice of inheritance changes abruptly. This is a limiting statement about selection across policies. It does not describe a sudden change within a training run.

There is also a **finite guarantee for every optimum**. Put $\epsilon=(t+3/2)/q^2$. For the 48-bit experiment, $\epsilon<0.000030518$.

| Weight on immediate score | Feasible objective, at least | Implication for the selected learner after practice |
|---:|---:|---:|
| 49% | 0.51 from the spread policy | $F\ge 1-24.5\epsilon>99.925\%$ |
| 51% | 0.50 from the complete-answer policy | $F\le 1/2+25.5\epsilon<50.078\%$ |

Substitute $I\le 1+\epsilon-F$ into each objective and compare with the feasible score. No choice between tied optima can remove this separation. An optimizer with objective shortfall $\delta$ can loosen either bound by at most $50\delta$.

### The extra capacity required

To reach $I\ge 1/2-o(1)$ and $F\ge 1-o(1)$ together requires $K(t+3/2)\ge(1/2-o(1))q^5$. For $t=\Theta(q)$ this means at least $4\log_2 q-O(1)$ inherited bits. Four symbols $a,b,c,d$ suffice with $q-1$ trials. More generally, for trial exponent $1\le\alpha\le2$ the least leading memory coefficient for both goals is $5-\alpha$ in units of $\log_2 q$. Send the entire left tuple and a bin index for the right pair. A bin of at most $\lceil q^\alpha\rceil$ candidates suffices. This matches the bound to leading order.

## What if memory must stay at 48 bits?

**Exam named after practice.** Suppose only $G$ bits survive practice, no transcript or extra registers. The teacher knows the whole world, the test request is independent of practice given that world, and the cost of computing the message is unrestricted. Then for any task family, practice cannot increase the optimal final score over the optimal immediate score. The teacher can sample the final $G$-bit state directly from its conditional law given the world and send it. The immediate decoder then has exactly the same joint distribution of state, test and correct answer. Conversely a learner can ignore practice. The same argument applies to deterministic optima by fixing random tapes. In this example the resulting ceiling is $1/2+1/(2q^2)$ at both times.

**Exam named before practice, after inheritance.** Keep the same exam distribution, number of trials and final 48-bit limit. Let the learner know which problem will be graded before it starts practicing. The two score bounds and the finite 49% versus 51% result still hold. To see this, couple the two possible practice runs by fixing random tapes for each. When the initial left prediction is correct, follow just the run for the right exam. This is the one that must get the missing pair right for $Z_t=2$. It still has at most $t+1$ chances on the branch used in the proof. Reverse the roles for a correct initial right prediction.

For the construction, inherit $a,c,d$. Once the exam is named, keep $a,c$ for the left exam or $c,d$ for the right exam. The third register becomes available. In a public sequence of $q-1$ trials submit candidate values $1,\ldots,q-1$ for the missing symbol. Set the register to zero initially. Write the candidate on success and otherwise leave it alone. A final zero means the missing symbol was zero. The learner can output its answer from these three registers. It achieves $I=1/q$ and $F=1$.

All persistent data fit in 48 bits. This accounting treats the trial number and the exam name as public inputs, with a fixed schedule and no private timing channel. It counts neither the fixed controller nor transient logic as learned state. The learner can solve either problem on demand. It cannot retain the complete solution to both in 48 bits. If the teacher also receives the exam name before encoding, three symbols already suffice for immediate perfection.

## What survives changes in the experiment?

* **Different final exam.** Ask for the pair $(b,e)$, which no practice trial tested together. If one initial answer is correct, the other side contains one missing exam symbol. The same all-negative branch permits at most $t$ early successes and at most $q$ other worlds with the correct pair. Thus the new mean $F_{\rm pair}$ obeys
  $$
  F_{\rm pair}\le 1-2I+K/q^5+2K(t+q)/q^5.
  $$
  At the initial optimum and $K=q^3$ this tends to zero for $t=o(q^2)$. The spread policy achieves one. This test removes a benefit from simply repeating an old answer.
* **Continuous score.** For the two original problems use an optimal probabilistic forecast after practice. Under the spread policy the conditional entropy is zero. Under any initial optimum and $K=q^3$ the mean log loss after $t=o(q^2)$ is at least $(1-o(1))\log_2 q$ bits. A proof follows below.
* **Unreliable verdicts.** With independent flips of fixed probability below one half, an exact oracle can simulate the noisy one. The lower bound still holds. Repeat each trial an odd $O(\log q)$ times and use a majority. The probability of any error vanishes by the binomial tail bound and a union bound. The sufficient budget becomes $O(q\log q)$, still $o(q^2)$.
* **Richer feedback.** If a trial marks each incorrect coordinate separately, a learner storing $a,b,c$ can test one value for $d$ and one for $e$ per attempt. It reaches perfect performance in $q-1$ trials. The conflict disappears. Giving the learner two isolated verifiers has the same effect.
* **Closed loop.** With no external feedback, any number of self-generated examples is a randomized function of the message. The best achievable mean remains the initial optimum when computation is free. Here improvement uses a truthful external signal. Reusing a learned component changes which question that signal can answer.

### Log loss proof

Condition on random tapes. At the initial optimum, almost surely every world gets at least one initial answer right. This is necessary for equality in the first bound. The message and one bit specifying a correct side then determine that side. Give the side bit to the learner. Before practice at least $5\log_2 q-3\log_2 q-1=2\log_2 q-1$ bits of expected uncertainty remain about the world.

Given the message and correct side, the whole transcript is determined by the first successful trial on the other side, or its absence. After success both answers are determined. The branch count above bounds the probability of such a success by $2t/q^2$. The conditional entropy of this index is at most $1+(2t/q^2)\log_2(\max(1,t))=o(\log q)$ for $t=o(q^2)$. Thus at least $(2-o(1))\log_2 q$ bits remain. The sum of the two marginal answer entropies is at least the joint entropy, which is the world entropy. Divide by two and remove the free side bit. The explicit complete-answer policy has initial mean log loss $\log_2 q$, so the leading constant is sharp.

## Does the conflict survive if selection itself uses log loss?

**It disappears for two equally frequent problems.** The last proof changed the final measurement while still selecting for initial exact answers. Now select using probabilistic forecasts at both stages. Let $s=\log_2 q$. With $3s$ bits of inheritance the sum of the initial marginal answer entropies is at least the joint entropy, at least $2s$. Inherit $a,c,d$ and forecast the missing value on each side uniformly. This attains the initial minimum mean loss $s$ and the final minimum zero after $2(q-1)$ trials. A selection rule that scores partial knowledge can change the result.

**The conflict returns for unequal frequencies.** Suppose the left problem occurs with probability $p\in(1/2,1)$ both before and after practice. Keep the common practice run, with the exam named afterward and enough working memory to retain the results. Let $i,f$ be mean initial and final log losses divided by $s$. Take $t=2(q-1)$ and let $q$ grow. The entire limiting lower frontier is the line segment

$$
(i,f)=\big(2(1-p)+(2p-1)h,\quad 2(1-p)(1-h)\big),\qquad 0\le h\le1 .
$$

Inherit $a,b,c$ at one endpoint and $a,c,d$ at the other. Public randomization gives the segment in expectation. To minimize $wi+(1-w)f$, the choice switches at

$$
\boxed{w_c=2(1-p).}
$$

At $p=3/4$ this is again $1/2$. For fixed weights on opposite sides, optimal final loss changes from $o(s)$ to $(1/2+o(1))s$ bits per problem. This result scores probabilities throughout. The finite percentages in the earlier table apply to exact answers only.

**Proof.** Write $M$ for the inherited message and include independent random tapes in the conditioning throughout. Put $h=H(L\mid M)/s$. Even a predictor with those tapes has initial loss

$$
i\ge \{pH(L\mid M)+(1-p)H(R\mid M)\}/s
\ge 2(1-p)+(2p-1)h.
$$

For the final bound, give the learner the correct left answer. In a cell of fixed message, tapes and left answer, the right pair is uniform on some set of size $k\le q^2$. Its entropy is $\log_2 k$. Only one pair at a time can be removed on the all-failure path. After all trials the mean residual entropy in the cell is at least

$$
g(k)=\frac{(k-t)_+}{k}\log_2\max(1,k-t)
\ \ge\ 2\log_2 k-2s-3 \qquad(q\ge16).
$$

For $k\le t$ the right side is negative. Otherwise put $z=\log_2 k$. The term $(1-t/k)\log_2(1-t/k)$ is at least $-1$. The remaining difference to bound is $z-2s+tz2^{-z}$. This is convex on $[\log_2 t,2s]$ because $\log_2 t>2/\ln2$. Its endpoint values are at most $2$ and $4s/q\le1$, respectively. This proves the cell bound.

Now $\mathbb E\log_2 k=H(R\mid M,L)\ge 2s-H(L\mid M)$. Averaging gives $f\ge(1-p)\max(0,2-2h-3/s)$. For $h>1$ the initial loss bound is already worse than the second endpoint. The two constructions attain the limiting lower boundary for $0\le h\le1$. Substitution gives slope $w-2(1-p)$ in the selection objective, proving the switch. ∎

## What to measure

For a fixed environment and memory cap, keep the achievable pairs $(I,F)$ for one inheritance, or the full vector of scores at several budgets. For example, report $\sup\{F:I\ge i\}$ for stated initial requirements. Also measure whether practice works on combinations the learner never submitted. The separate best scores at each budget remain valid upper bounds.

The distinction between current performance and learning is longstanding. See [Soderstrom and Bjork](https://pubmed.ncbi.nlm.nih.gov/25910388/) and the evolutionary search motivation in [Lehman and Stanley](https://gwern.net/doc/reinforcement-learning/exploration/2011-lehman.pdf). [Barzilai, Wolf and Basri](https://arxiv.org/abs/2602.07992) study compositional learning with final rewards for a specified training procedure. The calculation here limits all adaptive policies under one explicit information channel. It does not claim that selecting high scores generally harms learning.

Run `python3 -B check_practice.py` for finite bounds and small exhaustive checks.
