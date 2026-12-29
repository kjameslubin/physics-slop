# Finch 14b

An experimental local conversational learner. Each response can change sparse projections. The application has a terminal, a browser, an explorer for individual token choices and reversible learning. The starting parameters are hand-authored or compiled from lexical resources. Conversation can add numerical weights without gradient descent. There is no pretrained generator or remote inference.

The system still frequently loses track of the speaker's intent, uses unrelated facts or gives a fragment instead of a useful answer. The experiments here demonstrate specific changes to behavior. General conversational improvement and GPT-2 parity remain open objectives.

## What changed in 14b

A partner can introduce entities and their capabilities. A second set of projections learns the arrangement of fields in an utterance. A new proposal can pull a predicate from a separate fact, apply the mapping between roles learned in other conversations, and realize the result using an observed word path. The participants and predicates can all be new to that path. Explicit capabilities take priority over supplied lexical abilities. A question about the real situation can recover the original assignment. A counterfactual proposal can still be confused with a fact.

A second learner measures the next reaction to a candidate plan. Credit uses the operation, input cues, reuse of earlier information, novelty, and the type of expression. It can reinforce or suppress proposals with similar combinations. Duplicate situations receive one vote. A partner's demonstration and feedback on a previous Finch response occupy separate blocks. Repetition of an idea, delight, a useful resolution and a request for repair are imperfect signals.

Recurrent intent features decay at different rates. These features activate compatible clause paths. Participants, topics, settings and other arguments are read from the shared situation. Ordinary completion has a causal attention term using the same event fields as dialogue. Every step consumes just the prefix available at that position. Plain completion and the dialogue planner still use different final decoders.

The base lexicon, ability links, intention channels, sentence components and gains are authored or compiled. WordNet supplies lexical relations and some short functions. Host code still supplies segmentation, extraction of roles, attention addresses, matching, limits on candidate sets, topical and grammatical tests, many response forms, persistence and numerical write rules. This is a hybrid. It uses neither a pretrained language generator nor gradient updates. It cannot reliably infer an arbitrary procedure simply from a few demonstrations.

The browser offers controls for `dialogue.agenda`, `dialogue.ground`, `dialogue.collect`, `dialogue.consequenceRead`, `dialogue.bridge` and `dialogue.prefixAttention`. Use numerical snapshots and the same initial messages for comparisons. The CLI tests in `src/agenda-test.mts` check transfer of a simple operation, the need for role and word weights, orderly removal, mismatched situations, a reaction and a writing goal. They are developer tests.

## Learning situation, intention and consequence

The new learner uses a sparse policy. Partner demonstrations add outer products from situation features to possible conversational operations. Prior projections from short phrases and semantic classes supply candidate intentions. Comparison pools evidence across different inputs. A separate response trace points to the operation Finch used. The next turn can add signed weights for resolution, approval, delight, uptake, confusion, correction and loss of interest. A context match determines how much a future decision changes. These indicators use surface cues and have no independent knowledge of how a speaker actually felt.

Role paths store learned order and inflections of event fields, with lexical edges between fields. Finch can propose a new sentence when two distinct earlier events support a mapping. The path must be compatible with the present context and argument types. Changes to the stored addresses can remove the ability to generate that sentence. The system also makes proposals from a small supplied network of settings, objects and goals. A temporary thread can keep a proposed detail available on a follow-up.

Use the controls `dialogue.education`, `dialogue.mapping`, `dialogue.imagination` and `dialogue.continuity` to inspect these components. Host code supplies syntactic analysis, candidate operations, inflection, comparison, suppression rules, many sentence frames and ranking heuristics. The model learns associations and sequences within those limits. Ordinary use can also create accidental associations. Experiments with repeated numerical imports are in `src/effect-test.mts`.

## Learning from demonstrations

A partner's words can supply both the situation and the response. The host also pairs a response with either side of the previous exchange. Only the partner supplies the response in this channel. A reaction to Finch changes a separate credit signal. An example does not establish a fact. The existing claim parser operates separately and can still mistake an example for a claim.

The new generator uses three types of sparse block.

- An observation projects words, situation features and possible referents into a common set of positions. Referents can come from lexical associations or learned facts.
- A continuation links one to four preceding symbols to possible next words and attention heads. Comparison aligns shared words or a sequence of different participants in corresponding roles. Decoding searches paths through the sparse weights. It can follow an argument into the current conversation or switch paths at a shared context. Candidate paths compete with earlier dialogue plans.
- Response credit increases or decreases the score of a construction in related contexts. It uses explicit reactions and return to newly introduced terms. The speaker may be correcting an idea while repeating it. Credit can go to the wrong operation.

Use `dialogue.imitate` to control observation, `dialogue.induce` for comparison and retrieval, `dialogue.generate` for competition with other replies, `dialogue.composition` for changing paths and `dialogue.consequences` for credit. Set each to zero to disable it. The code supplies segmentation, grammatical and discourse tests, attention roles, admissible alignments, search, score offsets and filters. These functions constrain what Finch can learn. The stored words are recoverable. Keep profiles private.

## Taking a conversational turn

A proposed direction has an initial line, a possible continuation, a reason, active roles and a set of new terms. The shared decoder competes over these ideas and ordinary replies. Candidate types include a test of a causal claim, an association between episodes, a contrast, a playful suggestion, an observed pattern or an event in a story. The continuation stays in temporary conversation state. A conjecture is not automatically projected as a fact.

The interest layer combines fixed sparse connections from the present situation to candidate moves with signed contributions from conversation. When a partner takes up distinctive terms, explicitly encourages an idea or asks to change direction, the system can add a sparse numerical block. Its signal is distributed over the active context features. A matching future turn can then select a different idea. Explicit encouragement carries more weight than overlap. A bare acknowledgement is insufficient. The evidence is noisy. Mere repetition can look like interest. A partner may want to change topics for reasons unrelated to quality.

Use the browser or CLI weight editor. Set `dialogue.initiative` to zero to disable proposals and `dialogue.uptake` to zero to remove the learned preference contribution. Replay the same turn after each change. Reset both values to one for normal use. `dialogue.grounding` controls additional checks on imported demonstrations, expression matches and questions. A new chat clears the active suggestion. Numerical preferences survive. Undo, export and import include the new blocks.

The host supplies the candidate operations, role matching, phrase forms, checks for endings, feedback cues and the numerical write rule. The model is hybrid. This does not demonstrate general fluency, robust attribution of intent or reliable free-form rule induction. The base model can fail to notice a new topic or misinterpret a follow-up.

## Use

Use Node.js 22.21.1. Run `npm install` then `npm test` in this folder. The authoring program uses the lexical resources in `../5.1/resources` including WordNet 3.0, with its license in the wordnet folder. A standalone copy can supply the same resources in `resources/`.

- Run `./finch web` for the browser and `./finch` for terminal chat. Run `./finch stop` to close the local service. Use a separate `FINCH14B_HOME` and `FINCH14B_PORT` together for a different service profile.
- Use `./finch solo` for an in-process conversation. Assign it a separate `FINCH14B_HOME`. Use `--direct` for a single command on that profile. Use one active writer per profile.
- Use `/new` to clear the current conversation and keep learning. Use `/memory`, `/forget N`, `/undo`, `/redo` and `/quit` in chat. Removing one lesson can leave other changes that depended on it. The journal retains earlier events.
- Run `./finch export FILE` to write a new numerical snapshot and `./finch import FILE` to load one into a new chat. Use trusted snapshots. This version reads 08 through 14 numerical blocks. Earlier readers lack the new block types. Separate versions use separate service profiles.
- Use `./finch weights dialogue`, `./finch tune dialogue.transfer 0`, `./finch replay`, and `./finch tune dialogue.transfer reset` to inspect a response with and without learned conversational preferences. Live edits and replay are also in the browser. Replay starts from the state before the selected turn. `./finch reload` refreshes parameters.
- Use `./finch study FILE` on authorized local text for reversible lexical associations. `./finch complete "some prefix"` and `./finch score "a sentence"` use the lexical channel. Completion and dialogue share lexical weights. Only dialogue uses the conversation planner.

Keep journals and snapshots private. The journal contains messages and traces. The sparse export carries roles, lexical sequences, examples and spelling projections. Words can be recovered from the numerical connections.

## Learning from an exchange

The active conversation includes a short history of the two speakers, competing speech acts, the selected response, and links to matching evidence. A question about an earlier choice can retrieve its source. A correction can change the effective support of a claim, modify the response preferred in a similar context or bind an unfamiliar expression to a known one. Asking for evidence alone should preserve a fact. When the same statement occurs several times, a reconstructed source link can be ambiguous.

Conversation weights project active lexical and situational cues onto response choices. Signed sparse outer products bind the active features to an accepted or rejected move. The reader compares feature overlap with that of earlier corrections. The dialogue gains for revision, similarity, transfer and conversation are editable. The inference code reconstructs a working interpretation from the active facts on each turn. It cannot reliably withdraw every dependent assertion.

Positive and negative examples add weights from lexical and grammatical features to a concept. The learner can propose a label for a new case when several examples share a feature. A counterexample can weaken this inference. Lexical coincidences, negation and role changes still produce errors. The algorithm can keep particular examples and retrieve them in subsequent conversation.

When a person asks a question again in different words, an answer with recorded support can link the two question forms. On later questions the learner can try the learned form and check the support for the answer. A demonstration after a follow-up question can also teach a reply with a variable phrase. It can depend on the previous conversational action. The bindings can fail if the speaker uses different syntax. A recorded source can be wrong.

The dialogue gains for rephrase and alignment control the new question and retrieval paths. Retrieval combines the roles supplied by the question, a feature for earlier chats, direct address and signed feedback. Redirecting a question can exclude a particular association from the current chat. General penalties apply only to some indirect matches. A later chat can still use the original fact. The host supplies rules for extracting requests, recognizing an explicit redirect, choosing variables, composing a short note, and selecting details from the response to a question.

## Learning which role matters

Finch 14b can compare linked events in user-supplied examples. Two predicate channels and six signed role comparisons contribute to the prediction. A new actor can occupy the same role. Changing which arguments match can instead select another example. Its comparison machinery assumes a short sequence of explicit clauses. It can confuse a coincidental match or a reply about something else with a lesson.

A second operation aligns a correction with a recent question and a preceding sentence. The learner stores projections for the question, nearby words, the left and right boundaries of a span and an output containing a variable. On a new request it scores competing spans. The words surrounding a slot can matter as much as the subject matter. A common phrase can admit a false match. Short examples with a distinctive cue work best.

The network view separates span, role and contrast connections. Tune dialogue.structure, dialogue.retrieval, dialogue.admission and dialogue.combine for comparison, answering from a source phrase, admission of earlier claims and shared sentence planning. Replaying a turn uses the state before the turn. A rule can make a previously learned premise relevant to a new question. Prior facts can still leak across stories or fail to return when they should.

## Learning inside a sentence

A reply starts with candidate meanings and sentence plans. Each active path can now emit a different word or phrase after the first word. The surface layer evaluates competing continuations at the current position. It uses the prefix, proposed continuation, source predicate and learned features. Selecting an edit changes the following word choices. This operates during decoding. Forced prefixes, trial continuations, replay and ordinary conversation use the same mechanism.

- Grammar retains the observed form of a predicate on a separate sparse input. The decoder combines this with cues about number, person and tense. It can still choose the wrong form for a complex subject.
- A modeled correction can add a conditional edit. The learner aligns its own words to the demonstration. Left and right context, grammatical classes, clause position and speech act can support an edit under a new subject. The host supplies alignment, feature definitions and an inventory of function words. Exact lexical edits require more context.
- Speech also changes the weights for full and contracted forms. Some counts are local to a particular pair. A shared feature can influence an unseen pair. A difference in register alone gives little evidence of understanding.
- A demonstrated question can map to an action's arguments. With several examples, the system can use a common WordNet verb group to decide when a new action fits. A question can also come from the person's own enquiries during a story. When the learner asks a question, a short answer can supply a missing detail about an event.
- Attribute weights pool descriptions of a participant across clauses. A conditional statement can connect a conjunction to a consequence. A subsequent denial can withdraw support for a previous conclusion. These operations have limited coverage of quantifiers, exceptions and time.

Try a new profile. Say “I made a bowl.” Then say “Try asking 'How long did it take to make a bowl?'” Start a new conversation and say “I made a small drum.” Inspect the proposed question in Network. The taught phrase and its context influence the answer. Use Learning to inspect individual projections. When a learned question contains Greek letters, those positions take values from the current conversation.

Use the weights panel or the CLI to adjust `dialogue.morphology`, `dialogue.edits`, `dialogue.links`, `dialogue.modeling`, `dialogue.pool` and `dialogue.exchange`. They govern inflection, edits, register, demonstrated questions, combining evidence and conversational actions respectively. Use zero to disable a contribution and reset to restore the default.

## What the implementation supplies

This is a hybrid system. TypeScript handles segmentation, substantial English parsing and morphology, evidence matching, role alignment, numerical addressing, proposal of candidate actions, retrieval, rule chaining, corrections and substantial wording. The host also supplies the candidate spans, event pair decomposition, role positions, identity checks, comparison and explanation forms, and sentence coordination. Hand-authored weights contribute to retrieval across chat boundaries and composition of clauses from active roles. The host also supplies substantial dialogue logic, story fragments, phrase segmentation, recognition of a modeled edit and the available grammatical transformations. Sparse learned projections can contribute new continuations and questions. The candidate repertoire still limits generation. Numerical projections influence interpretation, response choice, variable binding, counts, word selection, factual associations and transfer. The decoder scores words under competing candidate plans. Some steps have only one possible continuation.

The initial vocabulary, templates, semantic classes, attention weights, sparse address scheme, response features and learning rules are supplied. The learner can use a correction on a different subject. A successful example alone cannot establish that the learner discovered the underlying operation.

## Development checks

`npm test` builds the model, runs the inherited language and interface checks, and exercises numerical interventions in fresh processes. `src/repair-test.mts` uses synthetic conversations to compare matched starting states, remove and mute learned weights, transfer skills separately from facts, and test source and example sensitivity. The additional checks in `src/language-test.mts` exercise the surface decoder, binding a question to a new event, condition reversal, selective removal and numerical transfer in 27 new terminal sessions. The tests in `src/voice-test.mts` use 22 CLI launches to check teaching, cross-topic arguments, retraction, continued generation after a negative reaction and recombination with two separate imports. These are development tests.
