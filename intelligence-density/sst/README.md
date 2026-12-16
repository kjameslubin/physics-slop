# Same predictions, different costs of learning

[Mathematical paper · 4 pages](subspace-tuning.pdf) · [Experimental note](EXPERIMENTS.md) · [Interactive guide](index.html) · [All intelligence density notes](../INDEX.md)

Imagine teaching a warehouse assistant a new routing rule. Red items go to bay A, green to B, blue to C and yellow to D. You train it on examples, then ask for the capital of Germany. It answers **B**.

That happened in one of our training runs. Why would shipping affect geography? A language model scores each possible next word or fragment of a word, called a *token*. It reuses the same numbers, its *weights*, to calculate those scores across many different tasks. Reuse makes it possible to fit many skills into one model. It also gives a lesson about shipping a way to change a geography answer.

Ordinary supervised fine-tuning (SFT) adjusts weights to make the new answers more likely. [Chavan and colleagues](https://arxiv.org/html/2610.22293v1#S2) propose protecting the input and output patterns that each weight matrix amplifies most. This is **subspace tuning** (SST). The hope is that the old skills depend on these patterns and that the model can learn the new rule using the others.

The [paper](subspace-tuning.pdf) shows how a restriction can help an optimizer find a solution and why the same restriction can rule out every solution. The [experimental note](EXPERIMENTS.md) asks how to recognize those effects in a trained network.

## Why two equally capable models can learn differently

Can we predict how easy a model will be to teach if we already know every answer it gives? Let's build a machine small enough to see every step.

Start with a machine that adds four numbers. Inside, each input goes through a multiplier. The four multipliers are 4, 3, 2 and 1. A second, fixed stage divides each result by its original multiplier and adds the four results. For example, the second input goes through “multiply by 3, then divide by 3”. The two operations cancel.

Now swap the wires carrying the second and fourth inputs into the machine. Each number still gets multiplied and divided by the same amount. Adding in a different order leaves the sum unchanged. Even a test of **every possible input** would miss the swap.

Here is where the wiring matters. Apply the protection rule to the first stage and protect the three directions with the largest multipliers. Only the multiplier that starts at 1 can change. In the original machine that multiplier sees input 4. After the swap it sees input 2. The divisors in the second stage stay fixed during learning.

Give both machines the numbers **(−4, 0.01, 0, 0.99)**. They sum to −3. We want a score of +1, so each machine must gain four points. The old examples use only inputs 1 and 3. Changing the weight on input 2 or 4 keeps those old scores fixed.

The original machine can adjust only the weight on 0.99. Increasing that weight by one adds 0.99 to the score. The swapped machine can adjust only the weight on 0.01. The same increase buys just 0.01.

| Machine | What can change? | Gain per unit of weight change | Minimum change for four points |
|---|---|---:|---:|
| Original | Influence of input 4 | 0.99 | 4 ÷ 0.99 ≈ 4.04 |
| Swapped | Influence of input 2 | 0.01 | 4 ÷ 0.01 = 400 |

The swapped machine needs **99 times as much weight change**. Divide the useful signal equally and each machine needs eight units. Put all the signal in input 4 and the swapped machine cannot learn the example at all. Remove the protection rule and their minimum costs agree.

**What this teaches us.** The swap changes which input the training algorithm can use. The two machines agree on every answer and even make identical predictions at every step of ordinary Adam training. Once we add protection, either machine can have the advantage. The factor of 99 measures distance in weight space. It says nothing about the time or number of examples needed to train a language model.

[Try the swap](index.html) · [Read the derivation on pages 1–2](subspace-tuning.pdf)

## Did protecting the model help?

Sometimes it helped precisely because it ruled out a tempting way to learn. Suppose an old cue now points to the wrong answer. The model can weaken the old cue or learn to use another one. Weakening the cue can damage the old skill. Protecting it forces the model to look elsewhere.

The [second half of the paper](subspace-tuning.pdf#page=3) proves a case where **every ordinary Adam checkpoint** that solves the new task has lost at least half the old answers. This holds for any common nonnegative learning-rate schedule under the stated assumptions. SST solves both tasks with a constant positive rate. In a second task the useful cue is itself protected, and the result reverses. Ordinary Adam can learn both tasks. SST cannot change the new answer.

We deliberately built both situations into a larger network. The first favorable test ended in an accuracy tie at 90% protection. When we added a distracting cue to the old examples and widened the network, the distinction became visible.

| Controlled follow-up | Ordinary training | SST at 90% or 99% |
|---|---|---|
| New cue is free | Learns the new task perfectly, keeps 24.6% of old answers | Gets both tasks completely right |
| New cue is protected | Gets both tasks completely right | Keeps all old answers, gets 0% of new answers right |

These are averages over 12 paired runs in a three-layer linear network. The [experimental note](EXPERIMENTS.md#two-tasks-designed-to-give-opposite-results) explains how we chose the examples and why the original tie matters.

## What happened to Berlin?

On Qwen3-0.6B we tried the shipping rule without inspecting the weights to find a favorable task. In the planned comparison, SFT and SST at 90% both kept 18 of the 19 old answers we tracked. They routed 118 and 114 of 128 new orders correctly.

In a stricter follow-up, both selected models routed all 128 orders correctly. Ordinary training kept 8 old answers and SST kept 18. Ten of the eleven ordinary misses were now bay codes. Had the model lost track of Berlin, or had it become too eager to answer with a letter?

We used six unrelated sentences to measure how much more or less likely each token had become. Subtracting that average shift recovered **nine of the eleven lost answers**, including Berlin. Tokyo stayed wrong. Both models still routed all the orders correctly. The advantage for SST fell from ten answers to one.

The lesson is to compare old skills at the same level of new learning, then check which errors a simple correction can undo. The [experimental note](EXPERIMENTS.md#did-the-model-forget-berlin) explains how a 4,096-byte correction works and why recovering an answer leaves open what the model remembered internally.

## Reproduce

* [Theory source and checks](source/README.md) cover the column swap, minimum weight changes and optimizer paths.
* [Experiment instructions](EXPERIMENTS.md#reproduce) cover the original [eight-completion pilot](EXPERIMENTS.md#eight-completion-pilot), [controlled networks](cases/CONTROLLED.md), [shipping runs](cases/README.md) and [calibration replay](source/calibrate.txt).
