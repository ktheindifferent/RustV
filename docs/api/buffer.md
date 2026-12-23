# Assemble and patch byte buffers

Use `std buffer` for fixed file offsets, explicit byte order and bounded output. For streaming reads and typed records see [binary](binary.md). For untyped byte slices see [bytes](bytes.md).

## Place fields by offset

This eight-byte header has a tag, a two-byte length, a signed adjustment and a reserved byte. The field order in the source can follow the calculation.

```rustv playground
use std buffer;
use std encoding;

fn main() -> result<unit> {
    let length = buffer.uint(4, 513, 2, true)?;
    let adjust = buffer.signed(6, -3i64, 1, true)?;
    let data = buffer.build(8, 0, [adjust, buffer.Patch(0, b"DEMO"), length])?;
    print(encoding.hex(data));
    let marked = buffer.patch(data, [buffer.uint(7, 1, 1, false)?])?;
    print(encoding.hex(marked));
    print(encoding.hex(buffer.fill(4, 165)?));
    ok(())
}
```

```text
44454d4f0102fd00
44454d4f0102fd01
a5a5a5a5
```

### `buffer.Patch`

Describe a replacement starting at a byte offset. Zero-length replacements are valid up to and including the end of the destination.

### `buffer.uint`

Make an unsigned field of one to eight bytes. Set `little` for least significant byte first. A value that needs a wider field returns an error.

### `buffer.signed`

Make a two’s-complement field from an `i64`. The signed range is checked before any narrowing.

### `buffer.build`

Create exactly `size` bytes with the indicated fill value in gaps. Sort by byte offset and reject overlaps and out-of-bounds writes. Buffers are limited to 128 MiB and 262,144 patches. The host or playground can impose a lower memory limit.

### `buffer.patch`

Apply a set of fixed-size edits to an existing buffer after checking every range. The same bounds and overlap rules apply as in `buffer.build`.

### `buffer.fill`

Repeat a single value from 0 through 255 to make a buffer of at most 128 MiB.

## Move a record or change its length

Copy the four digits two places to the right. They overlap the source. Removing the original two-byte prefix is a separate operation.

```rustv playground
use std buffer as b;
use std encoding;

fn main() -> result<unit> {
    let moved = b.copy_within(b"1234..", 2, 0, 4)?;
    print(encoding.text(moved)?);
    print(encoding.text(b.splice(moved, 0, 2, b"R")?)?);
    ok(())
}
```

```text
121234
R1234
```

### `buffer.copy_within`

Copy `size` bytes to `destination` from `source` in the same buffer. Overlap has the effect of taking a snapshot first. Both ranges must fit.

### `buffer.splice`

Remove the selected byte range and insert the replacement. Insertion removes zero bytes. Deletion inserts an empty value. The resulting buffer must fit within 128 MiB.

## Write sequentially

Start with a shared prefix, append a big-endian field and pad to a power-of-two boundary. The saved prefix can be used again.

```rustv playground
use std buffer as b;
use std encoding;

fn main() -> result<unit> {
    let prefix = b.append(b.writer(16)?, b"ID")?;
    let record = b.write_uint(prefix, 5, 2, false)?;
    print(int_text(b.position(record)));
    print(int_text(b.align(5, 8)?));
    print(encoding.hex(b.finish(b.pad(record, 8, 255)?)));
    print(encoding.text(b.finish(prefix))?);
    ok(())
}
```

```text
4
8
49440005ffffffff
ID
```

### `buffer.writer`

Start an empty writer with a maximum byte count up to 128 MiB. Every writing operation returns the new writer. A writer holds at most 262,144 nonempty chunks.

### `buffer.position`

Count bytes written so far.

### `buffer.append`

Append one byte sequence. An empty input does not consume a chunk.

### `buffer.write_uint`

Append an unsigned integer using the same width, range and endian rules as `buffer.uint`.

### `buffer.align`

Round up to a multiple of a nonzero power of two. An unrepresentable result is an error.

### `buffer.pad`

Fill the gap to the next aligned position. An already aligned writer keeps its size. An invalid boundary, fill byte or insufficient space produces an error.

### `buffer.finish`

Join the written chunks into one byte sequence. No padding is added.
