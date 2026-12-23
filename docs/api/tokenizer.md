# Tokenize bytes and text

Use `std tokenizer` to build a byte pair encoding (BPE) vocabulary. The first 256 IDs each stand for the byte of the same number. Later IDs stand for merged byte sequences. Every byte string has a representation, including empty input and invalid UTF-8.

## Learn pairs from samples

Training counts overlapping adjacent pairs inside each sample, picks the most frequent pair and replaces nonoverlapping occurrences from left to right. A tie goes to the lower pair of numeric IDs. The model below learns `in` and then `ink`. The unseen exclamation mark keeps its byte ID.

```rustv playground
use std tokenizer as tok;

fn main() -> result<unit> {
    let v = tok.train([b"ink ink", b"ink"], 280, 2)?;
    let ids = tok.encode_text(v, "ink!")?;
    print(f"{tok.size(v)} tokens, {list_len(tok.merges(v))} merges");
    print(f"{ids[0]} {ids[1]}");
    print(tok.decode_text(v, ids)?);
    ok(())
}
```

```text
258 tokens, 2 merges
257 33
ink!
```

### `tokenizer.train`

Pass byte samples, the maximum vocabulary size including byte IDs (256 through 65,536) and a positive minimum pair count. Training stops when no eligible pair reaches that count or the vocabulary is full. Boundaries between samples never merge. Input may contain up to 65,536 samples totaling 1 MiB. Training returns an error after a budget of 67,108,864 token visits in the counting passes. Use a smaller representative sample for a large corpus.

### `tokenizer.size`

Return one past the last valid ID. Use this value as the row count of an [embedding table](tensor.md#use-class-ids).

### `tokenizer.merges`

Return the ordered pairs. Pair `i` defines token `256 + i`. Preserve order when sharing rules between programs.

### `tokenizer.encode_text`

Encode the UTF-8 bytes of the supplied text. No normalization, case folding, splitting or special tokens are applied. Encode words or documents separately if their boundaries must be preserved.

### `tokenizer.decode_text`

Join all token bytes and check the result as UTF-8. Individual tokens can split a character. Use [incremental decoding](#decode-one-token-at-a-time) when the rest of a character might arrive later.

## Map IDs to source bytes

Here the first rule takes priority over the second. At each step the encoder takes the earliest available rule, resolving overlapping occurrences from the left. Byte offsets use the original input.

```rustv playground
use std tokenizer as tok;

fn main() -> result<unit> {
    let v = tok.vocabulary([(97,98),(98,99),(256,99)])?;
    let source = b"abcab";
    for item in tok.spans(v,source)? {
        let part = source[item.start..item.end];
        if tok.piece(v,item.id) != some(part) { return err("offset"); }
        print(f"{item.id} at {item.start}..{item.end}");
    }
    if tok.decode(v,tok.encode(v,source)?)? != source { return err("decode"); }
    ok(())
}
```

```text
258 at 0..3
256 at 3..5
```

### `tokenizer.vocabulary`

Build from ordered pairs of earlier IDs. An empty list makes the base vocabulary. Duplicate byte sequences and forward references fail. Each piece is at most 4,096 bytes. Together the 256 byte pieces and the learned pieces can occupy up to 16 MiB.

### `tokenizer.encode`

Return IDs for at most 1 MiB of input bytes. Encoding adjacent chunks separately can give a different sequence when a merge crosses the split. Both sequences decode to the same bytes.

### `tokenizer.spans`

Return one [token](../api-types.md#tokenizertoken) per encoded ID. The half-open ranges cover the input in order, without overlaps or gaps. Both offsets count bytes.

### `tokenizer.piece`

Look up the bytes for one ID. An ID outside the vocabulary gives `none()`.

### `tokenizer.decode`

Return the original bytes or an error for an unknown ID. Up to 1,048,576 IDs and 16 MiB of reconstructed bytes are accepted per call.

## Decode one token at a time

A four-byte character can cross several token boundaries. Save the returned decoder state after each successful call.

```rustv playground
use std tokenizer as tok;

fn main() -> result<unit> {
    let v = tok.vocabulary([(240,159),(140,177)])?;
    let (next,a) = tok.feed(v,tok.decoder(),[65,256])?;
    let (done,b) = tok.feed(v,next,[257])?;
    tok.finish(done)?;
    print(a);
    print(b);
    ok(())
}
```

```text
A
🌱
```

### `tokenizer.decoder`

Start with an empty UTF-8 prefix.

### `tokenizer.feed`

Return the next state and all complete text. Retain up to three trailing bytes. An impossible prefix or unknown ID fails and leaves the previous state usable.

### `tokenizer.finish`

Check that there is no incomplete trailing character.

## Save a vocabulary

Use the same vocabulary during training and prediction. A vocabulary with the same size can attach different meanings to an ID.

```rustv playground
use std tokenizer as tok;

fn main() -> result<unit> {
    let saved = tok.write(tok.vocabulary([(65,66)])?);
    let v = tok.read(saved)?;
    print(tok.decode_text(v,[256,67])?);
    ok(())
}
```

```text
ABC
```

### `tokenizer.write`

Return the RustV vocabulary file. The first eight bytes are `RVBPE1\r\n` followed by a little-endian eight-byte rule count. Each rule stores its right ID then its left ID as two little-endian 16-bit integers. The format contains no input or output text.

### `tokenizer.read`

Check the header, exact file length and all rules before returning a vocabulary. A truncated or extended file fails. See [the file converter](../text-models.md#convert-a-file-to-token-ids) for a command-line example.
