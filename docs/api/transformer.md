# Train a causal transformer

Use `std transformer` for small decoder models. Train with batches of token IDs, run the same weights one token at a time and save them in a [SafeTensors file](safetensors.md). [Flagwatch](../text-models.md#try-a-trained-model) includes a trained model you can run locally.

## Create a model

The model learns a row for each token and each position. Each block has causal multi-head attention followed by a two-layer feed-forward network with a ReLU. Both branches normalize their input and add their output to the residual. A final normalization and an independent projection give one score per vocabulary entry.

```rustv playground
use std transformer as tf;

fn main() -> result<unit> {
    let c = tf.Config(12, 8, 6, 2, 2, 10, 0.1f64);
    let model = tf.create(c, 48)?;
    let shapes = tf.shapes(c)?;
    let copy = tf.from_weights(c, tf.weights(model))?;
    print(f"{map_len(shapes)} matrices");
    print(f"{tf.config(copy).heads} attention heads");
    ok(())
}
```

```text
15 matrices
2 attention heads
```

### `transformer.Config`

Specify vocabulary size (2 to 65,536), maximum context (1 to 4,096), width (2 to 4,096), number of heads, number of blocks (1 to 64), hidden width (1 to 16,384) and dropout probability in `[0, 1)`. Heads must be positive and divide the width. The parameter limit is 16,777,216 elements. Construction stores the fields. Operations that use the configuration validate it.

### `transformer.create`

Initialize from a configuration and seed. Embeddings use a uniform range from −0.2 to 0.2. The remaining matrices use Glorot uniform initialization. The model has no biases or learned scale and shift in normalization.

### `transformer.shapes`

Check the configuration and return the required matrix dimensions by name. The `embedding`, `position` and `projection` matrices have shapes `[vocabulary, width]`, `[context, width]` and `[width, vocabulary]`. Block `i` adds `block.i.q`, `block.i.k`, `block.i.v` and `block.i.o` of shape `[width, width]`, plus `block.i.up` and `block.i.down` mapping to the hidden width and back. Block numbers start at zero.

### `transformer.weights`

Get the parameter map, suitable for [Adam](autodiff.md) or direct inspection.

### `transformer.from_weights`

Make a model from a configuration and parameter map. Every expected name and shape must match and there must be no extra entries.

### `transformer.config`

Read the configuration stored in a model.

## Score selected positions

For next-token training, shift each row one place to get its labels. Here the plan scores just two positions. The first label in each row is the token after position zero. The second is the token after the whole prompt.

```rustv playground
use std transformer as tf;
use std tensor as t;
use std autodiff as ad;

fn main() -> result<unit> {
    let c = tf.Config(6, 8, 4, 2, 1, 8, 0.1f64);
    let m = tf.create(c, 4)?;
    let plan = tf.plan(c, 3, [0, 2])?;
    let ids = t.indices([2, 3], [0, 1, 2, 2, 3, 4])?;
    let labels = t.indices([2, 2], [1, 3, 3, 5])?;
    let logits = tf.predict(plan, m, ids)?;
    let shape = t.shape(logits);
    print(f"{shape[0]} prompts, {shape[1]} positions, {shape[2]} scores");
    let trace = tf.objective(plan, m, ids, labels, none())?;
    let loss = t.data(ad.output(trace))[0];
    if loss < 0f64 { return err("negative loss"); }
    let state = ad.adam(tf.weights(m))?;
    let (next, _) = tf.train(plan, state, ids, labels, 7, 0.001f64, 1f64)?;
    print(f"{ad.updates(next)} update");
    ok(())
}
```

```text
2 prompts, 2 positions, 6 scores
1 update
```

### `transformer.plan`

Build a reusable graph for a configuration, a positive step count within the context and a nonempty list of strictly increasing zero-based positions inside that sequence. Only those positions project to the vocabulary. A classifier can select the last position alone. Plans leave the batch size open. Individual [tensor limits](tensor.md) still apply to intermediate results, including attention scores.

### `transformer.predict`

Supply a plan, matching model and `[batch, steps]` tensor of integer IDs in the vocabulary. Return logits of shape `[batch, selected positions, vocabulary]` without dropout. Later tokens cannot influence earlier scores.

### `transformer.objective`

Also supply a `[batch, selected positions]` tensor of label IDs and an optional seed. Return a differentiable trace of mean sparse cross entropy. `none()` disables dropout. `some(seed)` enables seeded dropout on both residual branches during training.

### `transformer.train`

Use an Adam state initialized with all the weights. Supply the plan, state, IDs, labels, dropout seed, positive learning rate and nonnegative gradient norm limit. Zero disables clipping. Return the updated state and the loss from before the update. Use `transformer.from_weights(c, autodiff.parameters(state))` to evaluate the new parameters.

## Continue a prompt

The cache keeps the keys and values at every layer. Extending the prefix evaluates just the new query. The original cache remains available if you need another continuation.

```rustv playground
use std transformer as tf;
use std tensor as t;

fn main() -> result<unit> {
    let model = tf.create(tf.Config(6, 8, 4, 2, 1, 8, 0f64), 4)?;
    let prefix = tf.cache(model, [0, 1])?;
    let branch = tf.push_token(prefix, 2)?;
    let scores = option_ok_or(tf.logits(branch), "missing scores")?;
    let (state, ids) = tf.generate(branch, 3, 4, 0.9f64, 0.7f64, 41, none())?;
    print(f"{tf.length(prefix)} in prefix, {list_len(t.data(scores))} scores");
    print(f"{list_len(ids)} new tokens, {tf.length(state)} in cache");
    ok(())
}
```

```text
2 in prefix, 6 scores
3 new tokens, 6 in cache
```

### `transformer.cache`

Read a prompt of zero or more token IDs into a fresh cache for the model. Keys and values together may occupy at most 16,777,216 elements. A cache belongs to its original weights. Rebuild it after training or loading new weights.

### `transformer.push_token`

Append one valid token, returning an updated cache. Returns an error if the context or cache limit would be exceeded.

### `transformer.length`

Count tokens already processed, including the prompt.

### `transformer.logits`

Return the latest rank-one vector of scores for the next token, or `none()` for an empty cache.

### `transformer.generate`

Supply a cache, maximum number of new tokens, [sampling parameters](tensor.md#rank-and-sample-classes) `k`, `p` and temperature, a seed and an optional stop token. A positive count requires a prompt. Reserve room for the full count in the context. The returned cache and new token list both include the stop token if reached. Reusing the seed continues draws at the current absolute position.

## Save and load weights

Save the tokenizer or word list separately. Loading a file reconstructs the architecture and weights. To resume training with the same moments and step count, keep an [optimizer checkpoint](autodiff.md) as well.

```rustv playground
use std transformer as tf;
use std safetensors as st;

fn main() -> result<unit> {
    let model = tf.create(tf.Config(9, 12, 6, 2, 1, 8, 0f64), 5)?;
    let bytes_on_disk = tf.encode(model, "F32")?;
    let info = tf.inspect(st.parse(bytes_on_disk)?)?;
    let copy = tf.decode(bytes_on_disk)?;
    if info != tf.config(copy) { return err("configuration changed"); }
    print(f"Context length {tf.config(copy).context}");
    ok(())
}
```

```text
Context length 12
```

### `transformer.encode`

Write a SafeTensors file with `rustv-decoder-v1` metadata and floating weights in `F64`, `F32`, `F16` or `BF16`. Use `F64` for a lossless round trip. Smaller formats round values and can overflow.

### `transformer.inspect`

Check a parsed [SafeTensors directory](safetensors.md) against the model format and return the configuration without converting any weights. To spread the work across frames, load entries with `safetensors.read` and assemble the model with `transformer.from_weights`. Only reading the payload checks the actual values for finiteness.

### `transformer.decode`

Read the configuration from metadata, check the complete directory against the expected names, floating data types and dimensions, then load the weights. Reject nonfinite values and unknown model formats.
