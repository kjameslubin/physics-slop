# Finch 08 · Development

This is an early conversational development build. It is **not ready for owner testing**. It has no independent results. It has serious limitations in spontaneous conversation, reference tracking, scope and fluent expression.

## Start locally

Use Node.js 22.21.1. From this directory run `npm install`, then `npm test`. The build uses the lexical resources under `../5.1/resources` in this repository. A standalone source package can instead include a copy in `resources/`. The WordNet 3.0 data and license are in that resource directory.

- `./finch web` opens the browser. `./finch` chats in the terminal. Both share a local service. Run `./finch stop` to stop it. Use a separate FINCH8_HOME and FINCH8_PORT together for a new service profile.
- `./finch solo` is the interactive CLI with the same journal and inference in-process. Use a separate FINCH8_HOME. Do not use the same profile concurrently with the service. Append `--direct` to single commands to use that in-process path.
- `/new` clears working context. `/memory`, `/forget N`, `/undo` and `/redo` inspect and change recorded lessons. `/quit` leaves the terminal. The profile journal retains messages and earlier versions. Forgetting a lesson changes future attention. It does not purge private data or retract independent downstream lessons.
- `./finch export FILE` saves a numerical snapshot to a new file. `./finch import FILE` starts a new chat with those blocks. Use only a trusted snapshot from the same build. Keep the journal and snapshot private. Words are recoverable from numerical addresses and projections.
- Network shows the chosen words, alternative paths, evidence, new sparse connections and live coefficients. `./finch weights dialogue`, `./finch tune dialogue.expression 6`, `./finch replay`, `./finch tune dialogue.expression reset` and `./finch reload` also work in the terminal. Replay uses the state before the chosen turn. It writes no lesson.

## What is actually learned

The starting model, vocabulary and English machinery are handcrafted or compiled from the supplied lexical data. No pretrained generator or gradient optimization is used. The model has no network dependency for inference. The local chat service binds to an internal loopback interface.

A new association adds a sparse block connecting semantic role positions to vocabulary units. Additional weights connect content words to roles and word-specific prefix features to character units for new spellings. Blocks are flat input-index, output-index, Float32-weight triples with numerical boundaries. The same numerical contents are read after restarting without transcripts. Sparse memory is highly local and can represent literal parts of a lesson.

When a teacher aligns two expressions, the model can bind repeated constituents as variables, use the mapping on other inputs and sometimes compose several mappings. It can acquire a conversational move by binding a context to a demonstrated question. The role inventory, alignment procedure, conversational features and learning machinery are supplied. The teaching example determines the mapping. Learning a phrase alone does not establish a general improvement in reasoning.

The chat model is a hybrid. Host-side TypeScript performs phrase recognition, inflection, alignment and variable substitution, category traversal, routing, and substantial reply planning including authored wording. The decoder scores competing plans at each token. A constrained plan can give the only available word. The earlier recurrent decoder and WordNet resources remain available for lexical answers and general completion. The general completion channel still lacks the full chat learning path. Never interpret word probabilities as factual confidence.

## Evidence and limits

`src/transfer-test.ts` exercises fresh CLI processes using public invented examples. It checks two-way transfer of one expression, isolated transfer and removal of a question, preservation of a different meaning and recovery from weights alone. The inherited tests exercise the older recurrent components in isolation. These are development checks. They do not certify English competence or teacher-driven improvement on unfamiliar situations.

Changes in word order can defeat an interpretation. An inferred sentence can be wrong, an old correction can compete with its replacement, and a previously useful action can recur after the subject changes. A person should review learned information before relying on it.
