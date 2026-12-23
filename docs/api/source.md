# Inspect and edit RustV source

Use `std source` for editor commands, code generators and tools that process RustV files. It shares the compiler's scanner, integer reader and escape rules. Comments and whitespace remain in the original source so edits can preserve them. Use the compiler to check names, types and the grammar of a complete program.

## Locate a call and its arguments

Pass the opening delimiter's token index to split arguments. A comma inside another call or a quoted string stays with that argument.

```rustv playground
use std source as s;

fn main() -> result<unit> {
    let code = "// front panel\n  draw(12, point(4, 7), \"x,y\")";
    let tokens = s.tokenize(code)?;
    let pairs = s.matching(tokens)?;
    let first = tokens[0];
    if first.kind == s.Kind::Name && s.identifier(first.word) {
        print(f"{first.word} at {first.line}:{first.column}");
    }
    let close = tokens[pairs[1]];
    print(close.word);
    for section in s.arguments(tokens, 1)? {
        print(tokens[section.first].word);
    }
    ok(())
}
```

```text
draw at 2:3
)
12
point
"x,y"
```

### `source.identifier`

Check the spelling of one name and reject the compiler's reserved names such as `let`, `if` and a lone `_`. This uses the same rules as the compiler's name parser. A particular position can have additional restrictions such as a builtin type name or an existing binding.

### `source.tokenize`

Scan up to four MiB of UTF-8 text into at most 262,144 tokens. Each token includes its exact spelling, half-open byte range, one-based line and one-based Unicode scalar column. Whitespace and line comments are skipped. A tab advances one column. Invalid input such as an unterminated string returns an error at its starting location.

The scanner keeps numeric candidates together so the parser can check their spelling later. For example `1e+` is one candidate. Some operators such as `>=` consist of two tokens. A formatted string is a prefix followed by a quoted token.

### `source.matching`

Check parentheses, brackets and braces for proper nesting. Each delimiter points to its partner in the returned list. Other entries store their own index. Indices refer to the original token list.

### `source.arguments`

Read one delimited group as a list of half-open token ranges. Empty groups and a final comma are supported. Empty arguments and unbalanced delimiters anywhere in the token list produce an error. This routine groups punctuation and does not resolve generic types.

## Read and generate literals

Validate an integer against an application limit before using it. Keep escaping separate from source editing.

```rustv playground
use std source;

fn main() -> result<unit> {
    let sample = source.integer("0b1111_0101", 255)?;
    print(int_text(sample));
    let title = source.quote("snow 雪\nline 2");
    print(title);
    print(source.unquote(title)?);
    ok(())
}
```

```text
245
"snow 雪\nline 2"
snow 雪
line 2
```

### `source.integer`

Read an unsigned magnitude no larger than the inclusive limit. Use decimal or a `0b`, `0o` or `0x` prefix. Place underscores between digits. The caller handles signs and type suffixes. Words over 256 bytes are rejected.

### `source.quote`

Generate a complete double-quoted RustV literal with escapes for backslashes, quotation marks and control characters.

### `source.unquote`

Decode one complete ordinary double-quoted literal. The compiler's escape rules check ASCII byte escapes, Unicode scalars and the placement of digit separators.

## Apply a focused edit

Offsets refer to the unmodified UTF-8 input, even when an earlier edit changes the length. A zero-width change inserts text.

```rustv playground
use std source as s;

fn main() -> result<unit> {
    let old = "let pin = 2; // pin";
    let edits = [s.Change(10, 11, "13"), s.Change(12, 12, "  ")];
    let new = s.rewrite(old, edits)?;
    print(s.rename_tokens(new, "pin", "led")?);
    ok(())
}
```

```text
let led = 13;   // pin
```

### `source.Change`

Describe a replacement with a start byte, an exclusive end byte and the replacement text. Use an empty replacement to delete the selected bytes.

### `source.rewrite`

Apply ordered, disjoint changes. All offsets must lie on character boundaries. Both the original text and the resulting text are limited to sixteen MiB.

### `source.rename_tokens`

Replace complete identifier tokens across the input. Comments, strings, literal prefixes and unrelated longer names stay unchanged. Both names must use identifier spelling. This is a lexical change across all scopes. It skips expressions inside formatted strings and does not check for reserved names or binding conflicts.
