# What can you inherit if every answer changes?

The [growth experiment](GROWTH.md) lets discovery and lifetime learning test the same cutoff. Suppose the task changes with each lifetime. What can survive that change?

In this version of the [64-switch experiment](SPACE_TIME.md), each learner gets a fresh rule. An inherited pattern gives no advantage on the first question. It cuts the examples required for 90% mean accuracy from **67 to 11**.

| Random labels from this lifetime | No inheritance | Correct inherited pattern |
|---:|---:|---:|
| 0 | 50% | 50% |
| 10 | ≈50% | 89.001% |
| 11 | ≈50% | 94.149% |
| 66 | 88.968% | ≈100% |
| 67 | 94.129% | ≈100% |

## The family of tasks

All operations use binary arithmetic. A question names a subset of 64 switches. The answer says whether an odd number of those switches are on. A fresh fair bit $b$ decides whether to reverse all the answers in this lifetime.

The first eight switches $w$ are fresh independent fair bits. They determine the other 56 switches through a shared rule $Aw+c$. Draw the 56 by 8 matrix $A$ and 56-bit vector $c$ uniformly once for the entire family. An informed learner gets those 504 bits. An uninformed learner knows the experiment but has no information from other lifetimes.

Split a uniform random question into masks $u,v$ for the two sets of switches. The answer is

$$
y=u^T w+v^T(Aw+c)+b=(u+A^Tv)^T w+v^Tc+b.
$$

With the inherited pattern, remove the known $v^Tc$ and compute the new mask $u+A^Tv$. This mask is uniform on eight bits because $u$ is uniform. Without inheritance, the unknown $c$ makes the 56 dependent switches jointly uniform and independent of the first eight in the single lifetime observed. Thus the same data present an eight-dimensional problem to one learner and a 64-dimensional problem to the other.

The independent $b$ makes any one answer a fair coin before this lifetime's observations. Its purpose is to isolate the benefit to learning. The number of labels needed is specific to independent uniform questions and noiseless answers.

## Exact accuracy

For $m\ge1$, subtract the first labeled example from each other example and the test. This removes $b$. Conditional on the first mask, all the resulting masks remain independent and uniform. The first label itself reveals nothing about the switches. We have $m-1$ equations in $d$ unknowns, with $d$ equal to 8 or 64.

A new mask in the span of the equations has a determined answer. Every other answer is a fair coin. Given rank $r$, the span covers fraction $2^{r-d}$ of all masks. Each new row increases rank by one with probability $1-2^{r-d}$. Starting at zero, this recurrence gives the exact best mean accuracy $(1+\mathbb E[2^{r-d}])/2$. More observations cannot reduce the optimum, so the adjacent rows establish both thresholds.

## Where the inheritance comes from

An earlier task can reveal its complete 65-bit rule through the empty mask and 64 singleton questions. Collect 16 such tasks. Their first eight switches give 16 input points and the other switches give the values of the shared affine map. The 15 differences from the first point span eight dimensions with probability 99.224%. In that event solve for $A,c$. Guess if recovery fails. With 11 random labels on a new task, the resulting mean accuracy is **93.806%**. The discovery cost here is 1,040 chosen labels. This is one construction, with no optimality claim.

In contrast, one label from each of any number of independent lifetimes gives no information about the family. Each fresh $b$ hides that label. The distribution of examples across tasks matters even at a fixed total count.

## What got smaller?

One fully specified task fits in 65 bits. The inherited pattern alone takes 504 bits. For $K$ fully specified tasks, separate storage uses $65K$ bits and a shared representation uses $504+9K$ bits. The layouts tie at nine tasks. The latter saves space starting at ten, provided the map can be shared. These are costs of two explicit layouts. Neither comparison counts execution work or claims a lower bound at 90% accuracy.

This is a binary example of learning a shared representation. [Tripuraneni, Jin and Jordan](https://proceedings.mlr.press/v139/tripuraneni21a.html) study this broader question for linear models. The example gives a testable distinction between initial performance, the number of examples needed to learn, and the storage needed to run. It does not model biological evolution.

Run `python3 -B check_inheritance.py` for exact rational calculations and an independent two-switch enumeration.
