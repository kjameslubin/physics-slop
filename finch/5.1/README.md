# Finch 05 · Live weights (5.1)

Finch is a hand-designed recurrent word model with a local chat application. This release can learn definitions with several words, store a cause separately from an observation and show how it applies a lesson to a new subject. It uses no training, pretrained model, external inference API or web search at runtime.

## Start

Run `./finch web` from this directory with Node.js 22.15 or later. Run `./finch` to chat in the terminal. The release contains JavaScript and weights, so you can use it offline without installing packages.

Both clients share a local SQLite journal. Finch 05 uses its own loopback service and starts with an empty journal. It does not read any Finch 04 chats. Set FINCH5_HOME and FINCH5_PORT together for a separate profile. Stop the service with `./finch stop`.

If you are upgrading a running 5.0 service, stop it once and run `./finch web` in this version. Refresh any old tabs once. Version 5.1 uses the same journal and the same base model.

## Change weights during a conversation

In **Network**, select a turn, then open **Live weights**. Search by name or description. Enter a number and select **Apply & replay**. This saves the weight for your local profile. Both clients use the new value on the next request. The explorer shows the active model ID and marks older traces. Select **Edited** to see your changes. **Reset weight** removes the selected adjustment. **View original** changes only the displayed trace.

Try a controlled example.

1. Say `A vadrin means a forest bird.` and inspect the reply.
2. Change `category.position` from `-0.35` to `-2.6`. Compare the categories under the two replies. In an empty profile, the selected category changes from “bird” to “forest” even though the sentence stays the same.
3. Reset the weight. The replay should select “bird” again.

Replay reconstructs the state immediately before the selected turn and uses greedy decoding. A saved sample can differ even with identical weights. A replay never writes a lesson, edits a chat or clears redo. The saved lesson retains its original interpretation. To actually teach with different settings, enter a new message. Chat undo and redo leave the weight adjustments alone.

The same controls work from a second terminal while the browser is open.

```sh
./finch weights category
./finch tune category.position -2.6
./finch replay --json
./finch tune category.position reset
./finch reload
```

Use `./finch replay` for the latest turn, or `./finch replay 3` for journal event 3 if it is still in the current chat window. Interactive commands use a slash, for example `/weights topic` and `/replay`. The JSON trace contains the model ID in `weights`. Older turns have no recorded ID.

### Files and scope

The service checks both files before each request. The browser also checks for updates every 1.7 seconds while visible. No background service reads your other files. A valid change takes effect between requests. Use **Replay** to evaluate an earlier turn with the active weights.

- `tuning.json` in the profile directory is a small map of numerical adjustments, for example `{"category.position":-2.6}`. It is optional and starts empty. The editor writes it by atomic replacement. Use `{}` to clear all adjustments. The profile directory defaults to `~/.finch-5` and can be changed with `FINCH5_HOME`.
- `weights.json` is the full base model. A live replacement can change the 2,031 listed coefficients, token biases and initial word scores. The service checks the remaining structure and content against the model loaded at startup. Keep vocabulary, fact tables, addresses and wiring fixed. Changes to code or network layout need a rebuild and restart. Use a new profile if identifiers change.
- The profile values take precedence. Use finite numbers in the range −1024 to 1024, with decay limited to −1 to 1. An invalid file leaves the running network on its last good revision. Fix the file before restarting. `./finch reload` forces a check and reports errors. The base ID is the SHA-256 of the model file. With edits, the active ID hashes the base ID, a newline and the sorted numerical adjustments.

These controls change the shared computations. Chat lessons still use the Finch 05 structured journal. Weight tuning does not convert that journal into a weights-only learning system.

## Teach a reason

Use a made-up name, a verb and a reason of your own. For example, start with these turns in order.

```text
Why does a lorven glow?
Because it stores light.
A hundlin is a lorven.
Why does a hundlin glow?
What does a hundlin store?
```

Finch first identifies a gap in its knowledge. The next turn supplies an explanation. The chat saves the two clauses as one lesson. It can apply that lesson to a member of the category. In Network, inspect the category link and the source of the inference. This kind of inference can have exceptions.

Select the word “because” in the explorer and try “since.” A trial uses the journal state immediately before the selected turn and leaves your chat unchanged.

To check the effect of a lesson, start a new chat, ask the question again, then select Learning and forget the causal lesson. Try the question again. Undo can restore a forgotten lesson. Undo also applies to ordinary chat messages. A new edit after undo discards the redo branch.

## Teach a meaning

```text
A fessel means a small bird with silver feathers.
What does a fessel have?
Why is a fessel an animal?
What word means a small bird with silver feathers?
```

The model retains the phrase and attempts to identify the category inside it. A short definition can therefore support a new question about category membership. Parsing a phrase can fail, especially for multiple clauses, new verbs, pronouns, or several possible senses. Check the active lesson after teaching it.

## Terminal

```sh
./finch say "A fessel means a small bird with silver feathers."
./finch new
./finch memory
./finch read "Why is a fessel an animal?" --json
./finch complete "A fessel means"
./finch try "Why does ice float?" "Ice floats on water since"
./finch score "Sleep supports learning."
./finch status --json
```

- `say` updates the journal. `read` uses saved lessons and an empty conversational context. `try` takes a question and a forced prefix. `complete` bypasses chat interpretation. `score` reports the cost of each supplied token in bits. Lower cost means the word was more predictable. A spelling outside the vocabulary maps to the unknown token until it has a local entry.
- `--sample` draws words at temperature 0.75. Greedy generation shows probabilities at temperature one. These probabilities describe word selection only. A probability near one can occur when a phrase or a grammatical rule strongly constrains the next token. It does not establish factual accuracy.
- `memory`, `forget N`, `undo`, `redo`, `new`, `stats` and `status` are available in the CLI. Interactive commands start with a slash. `/quit` exits the terminal chat.

## What was supplied and what changes

The fixed decoder scores individual tokens. Sparse affine projections and clipped linear units track the current subject, predicate, complement, clause position and connector. The decoder can join a claim to a supporting clause, then move to a third statement. The prefix influences later scores. For tightly constrained clauses, the next word is often effectively determined.

Chat is a hybrid system. Hand-authored neural attention selects spans and scores associations. TypeScript also performs lexical lookup, binds phrases, traverses category links, checks for conflicts, selects supporting facts and updates the journal. Some language decisions remain in these routines. This release does not meet a strict end-to-end weights-only requirement.

The fixed vocabulary has 154,827 output IDs, including inflections and control tokens. That count is not a measure of fluency. The model has 469 input operations, 612 shared decoder projections and 69 recurrent values per active link. The chat uses 117,659 WordNet senses, 47,716 short noun descriptions, 1,524 core edges and 70 additional hand-authored associations. The associations include explicit examples for continental drift and abstraction. For these topics, the model has been given the supporting knowledge. It did not discover those facts through chat.

Personal lessons add sparse links, phrase contents, optional category heads and cause links. A definition or a reason can preserve much of the wording you supplied. A question can change the selected subject, retrieve only one part or use the links in a new category path. The fixed grammar and word weights do not improve through chat. The model cannot reason reliably about arbitrary English. It will sometimes assert an incorrect property, pick the wrong topic, or retrieve a related fact that misses the question.

## Sources and code

- `src/author.ts`, `src/concepts.ts` and `src/knowledge.ts` build the lexicon and projection weights. `resources/core.json` contains concept links and aliases from an earlier Finch build.
- [Princeton WordNet 3.0](https://wordnetcode.princeton.edu/3.0/WordNet-3.0.tar.gz) supplies lexical relationships and dictionary material. The compiler keeps a subset of noun phrases and excludes illustrative quotations. Some descriptions are dated or offensive. See `resources/wordnet/LICENSE`.
- `src/propositions.ts` contains separate propositions and their associations. The [National Park Service overview of plate tectonics](https://www.nps.gov/subjects/geology/plate-tectonics-the-unifying-theory-of-geology.htm) and the [Open University introduction to continental drift](https://www.open.edu/openlearn/mod/oucontent/view.php?id=101227&section=_unit1.10) explain the geological example.
- `src/hearing.ts` authors the input weights and `src/attention.ts` evaluates them. `src/encode.ts` supplies the chat and graph operations. `src/language.ts`, `src/stream.ts`, `src/circuit.ts` and `src/model.ts` implement causal completion, recurrent generation and the vocabulary readout.
- `src/server.ts` owns the local service, CLI and journal. `ui` contains the browser client. Input limits are 128 chat tokens, 48 forced prefix tokens and 24 tokens per phrase. Generation stops at 108 tokens. The active state holds up to 4,096 lessons and the UI shows up to 52 recent turns in the current chat. Earlier events can remain on disk, including forgotten material. Keep secrets out of the journal.

## Verify

Run `node build/test.js` and `node build/live-test.js` to check the packaged model and the live controls. The second test uses a temporary model copy and invented lessons. To rebuild, install the pinned development dependencies with `npm install` and run `npm test`. This regenerates the JavaScript and weights.

The development tests include the reported conversation, other explanations, false premises, a different forced connective, 24 invented nouns, and 12 cases with invented category names. Each transfer case removes the cause as a control. These are development checks, not an independent benchmark.
