# Finch 08 · Development

This is an early conversational development build. It is **not ready for owner testing**. It has no independent results. It has serious limitations in spontaneous conversation, reference tracking, scope and fluent expression.

## Start locally

Use Node.js 22.21.1. From this directory run `npm install`, then `npm test`. The build uses the lexical resources under `../5.1/resources` in this repository. A standalone source package can instead include a copy in `resources/`. The WordNet 3.0 data and license are in that resource directory.

- `./finch web` opens the browser. `./finch` chats in the terminal. Both share a local service. Run `./finch stop` to stop it. Use a separate FINCH8_HOME and FINCH8_PORT together for a new service profile.
- `./finch solo` is the interactive CLI with the same journal and inference in-process. Use a separate FINCH8_HOME. Do not use the same profile concurrently with the service. Append `--direct` to single commands to use that in-process path.
- `/new` clears working context. `/memory`, `/forget N`, `/undo` and `/redo` inspect and change recorded lessons. `/quit` leaves the terminal. The profile journal retains messages and earlier versions. Forgetting a lesson changes future attention. It does not purge private data or retract independent downstream lessons.
- `./finch study FILE` reads local UTF-8 text and adds lexical associations. Each chunk creates a reversible block. `./finch complete "some prefix"` and `./finch score "a sentence"` use these connections after a restart. Only study text you have permission to use. Reversible lexical weights can disclose its contents.
- `./finch export FILE` saves a numerical snapshot to a new file. `./finch import FILE` starts a new chat with those blocks. Use only a trusted snapshot from the same build. Keep the journal and snapshot private. Words are recoverable from numerical addresses and projections.
- Network shows the chosen words, alternative paths, evidence, new sparse connections and live coefficients. `./finch weights dialogue`, `./finch tune dialogue.expression 6`, `./finch replay`, `./finch tune dialogue.expression reset` and `./finch reload` also work in the terminal. Replay uses the state before the chosen turn. It writes no lesson.

## What is actually learned

The starting model, vocabulary and English machinery are handcrafted or compiled from the supplied lexical data. No pretrained generator or gradient optimization is used. The model has no network dependency for inference. The local chat service binds to an internal loopback interface.

A new association adds a sparse block connecting semantic role positions to vocabulary units. Additional weights connect content words to roles and word-specific prefix features to character units for new spellings. Blocks are flat input-index, output-index, Float32-weight triples with numerical boundaries. The same numerical contents are read after restarting without transcripts. Sparse memory is highly local and can represent literal parts of a lesson.

When a teacher aligns two expressions, the model can bind repeated constituents as variables, use the mapping on other inputs and sometimes compose several mappings. It can acquire a conversational move by binding a context to a demonstrated question. The role inventory, alignment procedure, conversational features and learning machinery are supplied. The teaching example determines the mapping. Learning a phrase alone does not establish a general improvement in reasoning.

The chat model is a hybrid. Host-side TypeScript performs phrase recognition, inflection, alignment and variable substitution, category traversal, routing, and substantial reply planning including authored wording. The decoder scores competing plans at each token. A constrained plan can give the only available word. The earlier recurrent decoder and WordNet resources remain available for lexical answers and general completion. Both paths read the same local lexical weights. The completion channel does not apply the chat planner's inference rules. Never interpret word probabilities as factual confidence.

## Lessons from conversation

A teacher can respond to a poor turn with a better reply. Shared words can bind a variable in the original request to one or more positions in the demonstration. Finch can then ask a new question about a new subject. A separate sparse row connects context features to a local question or statement. Its inputs combine lexical identity, WordNet senses and their parents, learned categories and fixed conversational features. The Network view separates those connections from role, spelling and next-word weights. Live parameters include `dialogue.scope` and `dialogue.coverage`. A different contraction, word order or sense can still defeat the match.

Telling a short story can create an example containing a character, goal, problem and outcome. It can be adapted to another character. Some starting stories use hand-authored plot fragments. The host supplies narrative planning, pattern matching and much of the wording. Narrative context can still leak into unrelated claims.

Current facts compete before token generation. Recent name and place bindings can suppress earlier ones. An earlier version can still be relevant to a historical question. Frequent wording alone does not establish factual support.

## Conditional learning

A conditional example can connect one or two premise relations to a consequence. Repeated arguments supply the binding pattern. New conditional projections participate in a bounded sparse join. A direct correction can invalidate a conclusion. TypeScript supplies the grammar, slot alignment, inference and verbalization. Training by conversation determines the relations and their argument order. Some syntactic forms still give incorrect bindings. The learner treats the example as a general rule. It does not know when a premise is merely an illustration.

Working context can also bind alternatives to amounts in the same units. The programmer supplied comparisons, unit conversions and dialogue features. A demonstrated question or a rule about what to prefer can change the decision. Ambiguous units, alternatives and exceptions make its recommendations unreliable.

Ordinary lessons and explicit reading add local counts from one to three preceding tokens and grammatical features to the next token. Chat uses this signal to change the scores of available word choices. Reading alone does not teach factual reasoning. Copying a studied sentence shows persistence and carries no claim about generalization.

## Learning from explanations

When a speaker presents two relations and marks a third as their consequence, the model can propose a variable binding that joins the premises. The next conversation can use the learned binding on other entities. This is a one-example hypothesis. It may fail on similar phrasing and can infer a rule where only a coincidence was intended. The runtime supplies the logic of joining, a lexical check for abstract senses in location paths and the supported inventory of relation types.

Feedback about a plural, an article or how to begin an answer can also create a reusable form. The runtime supplies the recognition and transformation functions. The speaker supplies their values. These mechanisms only recognize a subset of ordinary English. New snapshots can carry a sixth role for context such as the project that a requirement belongs to. Do not use a newer snapshot with an older build.

## Which observation should matter?

A read head projects a question and its candidate facts onto participant, property and order features. English order words have initial gains. A teacher can supply the answer after a mistake. In a supported event question with multiple candidates, the model looks for a unique match to that correction. It can associate a new cue with a position in the sequence. Later reasoning uses the new numerical coefficients. Explicit matching information competes with this preference. This operation can generalize across different actors and verbs. An incidental word can also acquire an unwanted association.

A separate projection can learn which person in a relation answers a new type of question. It binds a known argument from the question to a position in the demonstrated relation. Only the cue, role and predicate are needed to use this mapping in another setting. A teacher can also demonstrate a comparative and its inverse by describing a pair from both directions. These are supported operations in a hybrid system. The positional features, lexical scoring, comparison mechanics and candidate interpretation are programmer-supplied.

Live controls for this stage include `dialogue.ordinal`, `dialogue.feedback`, `dialogue.explicit` and `dialogue.evidence`. The explorer shows separate counts of new selection and question weights. Local profile sizes include an eight-byte snapshot header and four bytes per block header, plus twelve bytes per sparse connection.

## Actions and consequences

Actions can produce changes in state. For a recognized transport event Finch can write a separate place projection. Current and earlier place questions can select different blocks. Locality weights on noun senses distinguish some possible containers from large regions and abstract uses. Learned spatial implications can operate across a small supplied vocabulary of related prepositions. These equivalences are approximate. A direct negative location can suppress a contrary inferred result.

A teacher can describe an unfamiliar item's function. A sparse projection from a verb and its object to the event then supports tool selection and an explanation. This adds an Outcome group to the explorer. Live controls include `dialogue.objective`, `dialogue.transport` and `dialogue.adjacency`. The read path can reconstruct default outcome coefficients for a lesson from an earlier build. It uses the old semantic roles and leaves the stored block intact. Use explicit zero coefficients to test the effect of muting this projection.

The host supplies parsing of actions, tests of argument compatibility, state transitions, the initial lexical sense weights and the set of possible responses. The system cannot reliably tell an incidental action from a function or a story from a fact. A summary is a selection from stored claims and can be incomplete.

## Connecting an explanation to a new example

A worked explanation can align repeated arguments across a conclusion and two premises. A learned implication contains connections from each occurrence to a shared role. An explicit rule can include a recipient as well as an item and an actor. Reassigning the two output connections can reverse who did what to whom. The implementation supplies unification, the supported grammar and the search for a chain. It can explain some membership judgments even on a fresh profile. Repeating an explanation does not by itself demonstrate learning to perform the operation.

The host checks several constraints on a single candidate, including membership, place and properties. Some single-turn hypothetical questions use a temporary change that expires with the answer. Most other statements still become persistent beliefs, including statements that the speaker may have intended only for an example.

A speaker can demonstrate different forms of a question for singular and plural objects. A numerical link to a grammatical feature helps choose the form for other objects. The number features and matching process are supplied. The teacher supplies the variants. Wrong examples or ambiguous endings can produce wrong agreement.

Counts have a sparse numeric projection in addition to the claim's usual role weights. The program supplies arithmetic and a limited set of initial effects. A later measurement can associate an unfamiliar action with a unit increase or decrease if the change matches the number involved. This mechanism does not learn an arbitrary law. It can assign the change to the wrong action and can confuse different groups. The tests reverse a learned effect, swap argument connections, and exercise temporary assumptions. The Network view includes Binding, Agreement and Quantity. Live controls include `dialogue.condition`, `dialogue.agreement` and `dialogue.countEffect`.

## Multiple examples and sources

The learner can read several independent one-premise implications together. If two different constants occupy the same positions in premise and consequence, the reader can propose a shared variable. The source blocks carry the examples and the read path reconstructs the pattern. This step creates no additional persistent weights. Removing either of two necessary examples disables the corresponding generalization. The live `dialogue.examples` gain sets the minimum support with a floor of two. This is a narrow form of structural generalization. Shared wording can be coincidental.

A speaker can introduce a view that differs from another claim. A separate role links the source, subject, relation and object. Finch can compare some reported locations with direct information. The host supplies the distinction between a reported and a direct claim, and assumes that someone who puts an object somewhere has seen the result. It cannot track all viewpoints, understand deception or reliably distinguish saying something from believing it.

The interpreter uses the support behind competing conclusions and suppresses some unsupported references to a prior situation. These checks are incomplete. An old situation can interfere, a rule about a specific object can fail to transfer, or a more recent statement can accidentally mask stronger evidence. The planner bounds lexical preferences when they compete with a stronger factual candidate.

## Evidence and limits

`src/transfer-test.ts` exercises fresh CLI processes using public invented examples. It checks two-way transfer of one expression, isolated transfer and removal of a question, preservation of a different meaning and recovery from weights alone. Additional checks isolate two conditional blocks, correct a premise, reverse participants, test lexical completion before and after undo, and carry a limit between replies. `src/credit-test.mts` changes individual coefficients and checks the effect on fresh CLI replies. The inherited tests exercise the older recurrent components in isolation. These are development checks. They do not certify English competence or teacher-driven improvement on unfamiliar situations.

Changes in word order can defeat an interpretation. An inferred sentence can be wrong, an old correction can compete with its replacement, and a previously useful action can recur after the subject changes. A person should review learned information before relying on it.
