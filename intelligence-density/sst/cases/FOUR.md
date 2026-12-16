# Same predictions, same Adam training path, opposite SST outcomes

[Three cases](README.md) · [Run the example](four.py) · [Numerical check](results/four.txt)

Two models agree on **every input**. Give them the same training data. They will still agree at every step of ordinary Adam. Under fixed subspace tuning, either model can solve a task on which the other cannot change a single answer. This is a construction for one trainable matrix. It isolates what a prediction alone cannot tell us about future learning.

## A classifier with four input coordinates

Use a binary label $y\in\{-1,+1\}$ and predict the sign of $h^T W x$. A correct prediction needs a strictly positive margin $yh^T W x$. Keep the output vector fixed. Set

$$
W_0=\operatorname{diag}(4,3,2,1),\qquad h=(1/4,1/3,1/2,1)^T.
$$

Name the four input coordinates $A,B,D,C$ in that order. Write the effective coefficients $h^T W=(a,b,d,c)$. Initially all four are 1. Use the following examples, with balanced labels. The independent sign $s$ is also balanced. The table gives $y x$, so each row specifies examples for both labels.

| Task | Signed input $y x$ | Starting margin |
|---|---|---:|
| Old | $e_A+0.6s e_D$ | 0.4 or 1.6 |
| Favorable | $-4e_A+e_C$ | −3 |
| Unfavorable | $-3e_B$ | −3 |

Train on either new task alone with binary logistic loss. Reset Adam's two moments to zero at the start. Use zero weight decay, the same nonnegative learning rate for all entries at each step, and no replay. The learning rate may change between steps. SST applies the [two-sided projection to Adam's proposed change](https://arxiv.org/html/2610.22293v1#S2) and keeps the initial basis fixed. Protecting three directions leaves only entry $(4,4)$ available. Both 90% and 99% round down to three of four here.

## Favorable case

**Every ordinary Adam iterate that solves the new task fails on at least half the old inputs.** Let $u=1-a$ and $v=c-1$. The derivative of logistic loss with respect to the margin is strictly negative. Each row of the gradient has a positive entry in column $A$ and a negative entry of one quarter its magnitude in column $C$. The other entries vanish.

For each row, the first Adam moments in these columns have opposite signs and absolute ratio 4. The second moments have ratio 16. Bias correction preserves both ratios. With a nonnegative epsilon, the magnitude of the step in $A$ is at least the magnitude in $C$, since $4/(4r+\epsilon)\ge 1/(r+\epsilon)$ for $r>0$. All entries of $h$ are positive. Adding the changes gives $u\ge v\ge 0$, and $d=1$.

Success requires $-3+4u+v>0$, so $u>3/5$ and $a<0.4$. The old margin for $s=-1$ is now $a-0.6<0$. No stopping rule can find a joint solution anywhere on this Adam path. An unrestricted matrix can represent a joint solution. The obstruction is how the optimizer gets there.

**SST can solve both.** It increases $c$ and leaves $a,d$ fixed. Once $c>4$ all margins are positive. With a constant positive learning rate, the projected step reaches this point in finite time. While the margin is nonpositive, the magnitude of the logistic derivative is between 1/2 and 1. The allowed gradient has one sign and magnitude at least 1/2, so its bias-corrected Adam step has a positive lower bound.

## Unfavorable case

Only column $B$ receives a gradient. Adam changes that column alone. It drives $b$ below zero in finite time at constant positive rate by the same derivative bound. All old margins stay fixed. For SST the projection removes the entire update at every step. The new margin stays at −3 forever. Refreshing the basis would also leave the model fixed here.

## Change only the internal representation

Swap columns $B$ and $C$ of the starting matrix. Write $W'_0=W_0 P$ for this permutation. Leave the head, data and training procedure unchanged. Then

$$
h^T W_0'=h^T W_0 P=(1,1,1,1)=h^T W_0.
$$

Under ordinary Adam the two models give the same margins and therefore the same gradients in the actual matrix coordinates. Their moments and steps agree. Induction gives equality of the two prediction functions throughout training. This holds for any common sequence of input batches with the stated optimizer and a loss that depends on the predictions alone.

The two matrices also have **identical singular values**. But the free right singular vector moves from $e_C$ to $e_B$, while the free left vector stays $e_4$. SST now keeps only entry $(4,2)$. It cannot learn the favorable task at all. It can learn the unfavorable task and keep every old answer. The spectrum and predictions alone do not determine which skill can be added.

| First step with positive new margin, learning rate 0.04 | Ordinary Adam, both models | SST, original | SST, swapped |
|---|---:|---:|---:|
| $-4e_A+e_C$ | 8, half of old answers correct | 82, all old correct | Never |
| $-3e_B$ | 13, all old correct | Never | 26, all old correct |

The [script](four.py) checks 200 steps, including equality of all four effective coefficients for the two ordinary Adam runs. The proofs give the two “never” results. The price of protecting old behavior can include slower learning even in the favorable example. A trainable head, replay, layer-specific methods, different optimizers or additional paths through a transformer can change the result.
