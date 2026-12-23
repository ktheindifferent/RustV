# Share packed records with a kernel

Use `std packed` when a device descriptor or file format fixes byte and bit positions. A declaration can drive a desktop parser, generate typed RustV helpers or accompany a kernel on the [`rustv-os` command line](../kernels.md#share-a-binary-record). For a stream whose records have variable lengths, see [`std binary`](binary.md).

## Describe a record

Declare the exact byte size after the name. Each field gives its storage format, name, optional array length and byte offset. This example assigns the top three bits of byte two to `kind` and the lower five to `code`.

```rustv playground
use std packed as p;

fn main() -> result<unit> {
    let record = p.parse("packed struct Event(4) { u16be id at 0; " +
        "msb(0,3) kind at 2; lsb(0,5) code at 2; u8 state at 3; }")?;
    print(f"{p.name(record)} uses {p.size(record)} bytes");
    for field in p.fields(record) {
        print(f"{field.name} at {field.offset}");
    }
    if let some(field) = p.find(record, "kind") {
        print(f"{field.width} bits");
    }
    ok(())
}
```

```text
Event uses 4 bytes
id at 0
kind at 2
code at 2
state at 3
3 bits
```

### `packed.parse`

Read one `packed struct` declaration. The record name must start with an uppercase ASCII letter. Use RustV identifiers of at most 64 bytes. Name each field once. Separate fields with semicolons and finish the last field with one too. Comments and integer literals use the [source scanner](source.md). An offset is relative to the start of the record. Gaps are legal. Two fields cannot claim the same physical bit, even when they count in opposite directions.

| Format | Meaning |
| --- | --- |
| `u8` or `i8` | One unsigned or signed byte |
| `u16le`, `i24be`, `u64be` and similar | Any multiple of eight bits from 16 through 64. Append `le` for little endian or `be` for big endian. |
| `lsb(first,width)` or `lsb_signed(first,width)` | Start at bit `first` counting from the low bit. Advance toward the high bit, then continue in the next byte. The first bit has the lowest weight. |
| `msb(first,width)` or `msb_signed(first,width)` | Start at bit `first` counting from the high bit. Advance toward the low bit, then continue in the next byte. The first bit has the highest weight. |

Signed fields use two's complement. Bit fields start at 0 through 7 and occupy 1 through 64 bits. An array like `lsb(2,3) mode[4] at 0;` packs four consecutive elements without rounding to byte boundaries.

The source and record each fit in 65,536 bytes. Use a nonempty record with up to 48 fields and 128 scalar elements total. Count a scalar as one element. Arrays must be nonempty. Invalid declarations return an error with a source location or limit.

### `packed.name`

Return the declared record name.

### `packed.size`

Return the complete size in bytes, including all gaps and trailing padding.

### `packed.fields`

Return the field descriptions in declaration order. Editing this list cannot change the validated layout.

### `packed.find`

Find a field by its exact name. Return `none()` for an absent field.

## Read and update named fields

Use an offset to skip a prefix and an index to select an array element. Pass index zero for a scalar. Each write returns an updated buffer, preserving every bit outside the field.

```rustv playground
use std packed as p;

fn main() -> result<unit> {
    let schema = p.parse("packed struct Pair(7) { u8 port at 0; i24le x[2] at 1; }")?;
    let seed = hex"aa00000000000000ff";
    let saved = p.write(schema, seed, 1, "port", 0, 12)?;
    let value = p.write_signed(schema, saved, 1, "x", 1, -540i64)?;
    let port = p.read(schema, value, 1, "port", 0)?;
    let x = p.read_signed(schema, value, 1, "x", 1)?;
    print(f"port {port}, position {x}");
    ok(())
}
```

```text
port 12, position -540
```

### `packed.read`

Read an unsigned element as `int`. Named operations check the full record extent, name, signedness and index before access. A missing tail is an error even when the first field would fit.

### `packed.read_signed`

Read a signed element as `i64`, extending the sign through the unused high bits.

### `packed.write`

Store an unsigned element. A value wider than the field returns an error.

### `packed.write_signed`

Store an `i64` only if it fits the selected signed width.

## Work with a single bit field

Pass a byte offset, a first bit and a width. The final argument selects low bit first when true. The order matches [`native.read_bits` and `native.put_bits`](native.md#read-packed-fields-without-a-heap).

```rustv playground
use std packed as p;

fn main() {
    if let some(data) = p.put_bits(hex"80ff", 0, 6, 21, 5, false) {
        if let some(value) = p.read_bits(data, 0, 6, 5, false) {
            print(f"{value} in bytes {data[0]} and {data[1]}");
        }
    }
}
```

```text
21 in bytes 130 and 191
```

### `packed.read_bits`

Extract one to 64 bits. Return `none()` if the first bit exceeds seven, the width is invalid or any required byte is missing. An unaligned 64-bit field can span nine bytes.

### `packed.put_bits`

Return the updated bytes, or `none()` on an invalid range or an oversized unsigned value.

## Generate typed helpers

Choose a freestanding writer for `native.Buffer` or a hosted writer for `bytes`. The same schema generates both. RustV callers work with typed fields and fixed arrays. The generated record is a logical value. Its in-memory representation has no role in the file format.

```rustv playground
use std packed as p;

fn main() -> result<unit> {
    let schema = p.parse("packed struct Axis(4) { i16le xy[2] at 0; }")?;
    let kernel = p.emit(schema, true);
    let application = p.emit(schema, false);
    if text_contains(kernel, "native.View") && text_contains(application, "read_Axis(bytes") {
        print("two readers for Axis");
    }
    ok(())
}
```

```text
two readers for Axis
```

### `packed.emit`

Generate a complete RustV source file. For `Axis` it defines `copy struct Axis`, `size_Axis()`, `read_Axis(data, offset)` and `write_Axis(data, offset, value)`. Unsigned fields become `int`, signed fields become `i64` and declared arrays keep their lengths, including one. Both readers return `option<Axis>`.

Pass `true` to read from `native.View` and write into `native.Buffer`. The writer returns `bool` and checks all values and the full record before its first store. Pass `false` to read from `bytes` and return `option<bytes>` on write. Both preserve unclaimed bits. Initialize reserved bits explicitly, for example by starting with zeroed bytes. Supply separate declarations with distinct names to avoid collisions with other source files.

## Embed one record in another

Use an earlier type in a later declaration. An array of records has a stride equal to the declared byte size of its element, including padding. Here each three-byte sample leaves its last byte untouched. The two readings start at offsets 1 and 4.

```rustv playground
use std packed;
use std buffer;

fn main() -> result<unit> {
    let code = "packed struct Sample(3) { i16be reading at 0; } " +
        "packed struct Row(7) { u8 kind at 0; Sample channels[2] at 1; }";
    let types = packed.parse_all(code)?;
    let row = types[1];
    let empty = buffer.fill(packed.size(row), 0)?;
    let data = packed.write_signed(row, empty, 0, "channels[1].reading", 0, -12i64)?;
    let value = packed.read_signed(types[0], data, 4, "reading", 0)?;
    let helpers = packed.emit_all(types, true)?;
    if !text_contains(helpers, "array<Sample, 2> channels") { return err("missing array"); }
    print(f"second channel {value}");
    ok(())
}
```

```text
second channel -12
```

### `packed.parse_all`

Parse one to 32 records in declaration order. Each name must be unique. Refer to earlier types in the same input. Child records occupy whole bytes, including their gaps. A second field overlapping any of these bytes fails validation. A record may have up to eight levels including itself and 128 scalar elements after expanding all children.

`packed.fields` lists the scalar fields in declaration order. Their byte offsets are relative to the outer record. Use `channels[1].reading` to address a member of the second child. If the leaf itself is an array, select its element with the separate index argument of `packed.read` or `packed.write`. The signed variants use the same names and offsets.

### `packed.emit_all`

Generate a single RustV source file for one to 32 layouts and all their dependencies. Shared declarations appear once. Conflicting definitions of the same name or more than 32 distinct records fail. Use `packed.emit` on a single outer record to include only the declarations it needs.

Each embedded member keeps its record type. A multi-record program also defines `valid_Name(value)` for each record. The writer checks the whole value, including every array element, before storing anything. This checks the field widths. Applications still need to check signatures, counts and other format rules. See [the partition table example](../kernels.md#describe-a-partition-table).
