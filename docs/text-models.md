# Build text models

Text prediction starts with a mapping from bytes to numbers. A [byte pair tokenizer](api/tokenizer.md) learns common pieces from representative samples. A model uses the resulting IDs to look up rows in a trainable matrix. Keep your training vocabulary with your weights. Rebuilding the vocabulary on the text you want to predict can change what a row means.

## Convert a file to token IDs

The [tokens program](../examples/ai/tokens.rv) writes one unsigned little-endian 16-bit ID per token. The data file has no header. Keep the vocabulary beside it. This representation makes it easy to read a batch of IDs by index. It can be larger than the input.

```sh
make compiler
build/rustv1 build examples/ai/tokens.rv -o build/tokens
build/tokens train 320 examples/ai/tokens.rv build/vocab.rvbpe
build/tokens encode build/vocab.rvbpe examples/ai/tokens.rv build/input.ids
build/tokens decode build/vocab.rvbpe build/input.ids build/copy.rv
cmp examples/ai/tokens.rv build/copy.rv
```

The trainer treats the file as one sample and requires two occurrences of a pair. Encoding and training read regular files up to 1 MiB. Decoding accepts up to 2 MiB of IDs. The program checks the complete result before replacing the output file.

## Prepare a batch

Split training and evaluation data before learning any merges. For a next-token task, move every label one position to the right in the original sequence. Two examples of three IDs give a `[2,3]` input tensor and a `[2,3]` label tensor. Keep document boundaries separate. Padding will count toward the loss unless you explicitly select which positions to score.

```rustv playground id=token-batch
use std tokenizer as tok;
use std tensor as t;

fn main() -> result<unit> {
    let v = tok.train([b"abab",b"abcd"],257,2)?;
    let first = tok.encode(v,b"abcde")?;
    let second = tok.encode(v,b"abced")?;
    let mut inputs = first[..3];
    let mut targets = first[1..];
    list_extend(inputs,second[..3]);
    list_extend(targets,second[1..]);
    let x = t.indices([2,3],inputs)?;
    let y = t.indices([2,3],targets)?;
    let table = t.filled([tok.size(v),4],0f64)?;
    let features = t.embedding(table,x)?;
    print(f"{t.size(features)} features for {t.size(y)} predictions");
    ok(())
}
```

```text
24 features for 6 predictions
```

The first token covers the bytes `ab`. The other three tokens of each sample are single bytes. The zero-filled table illustrates the shape, with four features for each of the six input positions. Start with varied rows when training a model.

## Predict a class

Give [`autodiff.embedding`](api/autodiff.md#train-on-token-ids) a learned table and the ID input. With raw scores shaped `[batch, steps, vocabulary]`, use `autodiff.sparse_cross_entropy` and the shifted labels. This avoids a separate array of class probabilities per target. Run the graph to record the loss, call `autodiff.gradients` and pass the derivatives to [Adam](api/autodiff.md#fit-one-weight-and-resume).

For prediction, stop at the scores. [`tensor.top_k`](api/tensor.md#rank-and-sample-classes) lists alternatives in order. Feed [sampled IDs](api/tensor.md#rank-and-sample-classes) to a [streaming decoder](api/tokenizer.md#decode-one-token-at-a-time). A partial UTF-8 character is normal between steps. An impossible prefix or an unfinished final character is an error. Use byte decoding when arbitrary binary output is allowed.
