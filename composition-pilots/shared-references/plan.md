# Can two frozen specialists use a new reference?

Lock the design before scoring. No downloads. Use SmolLM2-135M-Instruct and the cached DINOv2-small features of real STL-10 photos. The network weights stay frozen.

An episode has four temporary records. Each links an alias to one photo. A text request describes a transfer between two of the records. The task is to find a different photo of the requested category among four shuffled options. Change the names and the assignment in each episode. No image appears twice across test boards. This tests a temporary name for a category. It does not test recognizing an individual animal across photographs. The name binding, boundaries of the two mentions, photo crops and four candidate positions are supplied. The networks never get class labels.

Compare three representations at the two mention positions.

* A handle uses a normal one-token name with a local table linking its position to a visual key.
* A visual token replaces that embedding with a fixed random orthogonal projection of a centered DINO key, matched to the mean and scale of name embeddings. Reuse the projection across episodes.
* An identical placeholder at both positions removes name and visual identity from the sentence. It retains two distinct pointers by position. It tests how much of the job the supplied structure solves.

In each case a linear readout of frozen attention selects one of two mention positions. Fit the main readout only on ordinary names and text. Test the identical readout with all three representations. Also fit a second readout on projected tokens to measure the effect of local supervision. Use 256 independent training boards with paired questions. Score the untrained next-token preference between the two answer embeddings separately. The fixed visual lookup uses cosine similarity of centered last-layer CLS vectors. Center using the training split only. There is no learned image-to-word map.

Use 600 disjoint test boards with names absent from training. Each has one familiar and one held-out sentence construction, both with a sender and receiver question. Balance voice and question roles. Primary measure is both questions right on the same board on held-out language. Also report per-question results. Use paired bootstrap intervals resampling boards. Record the upper bound given a perfect text pointer, random vision weights, broken bindings, opposite roles, alternative photo order and the case where one always chooses the first mention. No tuning on test. Run a new intervention with fixed text and the two visual values exchanged. Use episode IDs to select example successes and failures after scoring.

Costs of pretrained encoders and precomputed image features are excluded. This is a test of using temporary references and transferring a supervised pointer. It cannot prove that training a new vocabulary from scratch is cheap or that the models can learn a protocol autonomously.

## Concrete readout

Use all 270 final-position attention heads. The 270 features are differences in attention paid to the two marked mention positions, in textual order. Train an L2 regularized logistic regression on standardized differences, with an intercept, regularization coefficient 1 on the sum loss and 20 Newton iterations. Use a fixed orthogonal random projection with seed 47. The 600 boards have 4,800 distinct test photos. The 256 training boards have 2,048 distinct training photos. Test sentence families hold out both the construction and question phrasing together. Gallery order is independent. Repeat the photo intervention by reversing only the two stored values downstream from the pointer. This intervention leaves text and the pointer itself unchanged.
