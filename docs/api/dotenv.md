# Read and edit project settings

Use `std dotenv` to read a specific UTF-8 file or validate text in memory. Open [the project editor](../toolchain.md#configure-project-settings) with `rustv env`. The editor keeps secrets out of command arguments. Values are data and never run as shell input.

## Read literal settings

In this example the URL fragment and dollar sign belong to the value. Only setting names reach the terminal. A malformed line fails the entire parse.

```rustv
use std dotenv;

fn main() -> result<unit> {
    let source = "URL=https://example.org/#start\nLABEL='$HOME'\n";
    let config = dotenv.parse(source)?;
    if map_get(config, "LABEL") != some("$HOME") { return err("changed label"); }
    for key in dotenv.names(source)? {
        if !dotenv.valid_name(key) { return err("invalid name"); }
        print(key);
    }
    ok(())
}
```

```text
URL
LABEL
```

### `dotenv.valid_name`

Accept 1 to 128 ASCII letters, digits or underscores. The first character must be a letter or underscore. Names are case-sensitive within the file.

### `dotenv.parse`

Read `NAME=value` pairs, blank lines and comments. The prefix `export ` is optional. Single quotes preserve their contents. Double quotes accept `\\`, `\"`, `\n`, `\r` and `\t`. Outside quotes, spaces at the edges are discarded. A hash at the start of a value or after horizontal whitespace starts a comment. A hash inside a quoted string or a URL fragment is literal.

Reject duplicate names, unterminated quotes, physical line breaks inside quotes, control characters other than tab, and unknown double-quoted escapes. Diagnostics for malformed input contain a line number and a reason. A document may have at most 1 MiB, 8,192 lines, 65,536 bytes per line and 1,024 assignments. The parser performs no interpolation, command substitution or file inclusion.

### `dotenv.names`

Validate the entire input and return just the names in source order. Comments and values are omitted.

## Manage a template

Generate a shareable template from a document, replace a value and remove a retired key. Review key names before publishing a template. Use synthetic inputs in tests and examples.

```rustv
use std dotenv;

fn main() -> result<unit> {
    let source = "# local only\nPORT=8000\nOLD=\n";
    let edited = dotenv.set_value(source, "APP_NAME", "Survey #1")?;
    let current = dotenv.remove(edited, "OLD")?;
    let example = dotenv.example(current)?;
    if example != "PORT=\nAPP_NAME=\n" { return err("unexpected template"); }
    print(dotenv.quote("Survey #1")?);
    ok(())
}
```

```text
"Survey #1"
```

### `dotenv.quote`

Produce one double-quoted value with escapes for backslash, quotation marks, carriage return, line feed and tab. Reject other control characters and values whose quoted form exceeds a line.

### `dotenv.set_value`

Return the edited text. Insert a missing key at the end or replace its assignment in place with a quoted value. Retain the trailing comment and unrelated lines. Recheck the complete result against all input limits. Changed documents end with a newline and use CRLF if the input contains CRLF.

### `dotenv.remove`

Return the document without the named assignment, including its inline comment. A missing name leaves a valid input unchanged. An invalid name or document is an error.

### `dotenv.example`

Produce one empty `NAME=` line for every key in order. Omit values, comments and blank lines. The result can be written to `.env.example`.

## Resolve a setting in an application

Choose the file explicitly. A one-off command or deployment can override a setting through [the process environment](env.md). This example uses a temporary directory so it never reads a real project's credentials.

```rustv
use std dotenv;
use std fs;

fn main() -> result<unit> {
    let dir = fs.temporary()?;
    let file = fs.join(dir.path, ".env");
    fs.replace_text_with_mode(file, "REPORT_FORMAT=csv\n", 0o600)?;
    let settings = dotenv.load(file)?;
    let format = dotenv.lookup(settings, "REPORT_FORMAT");
    if let none() = format { return err("missing REPORT_FORMAT"); }
    print("Configured");
    ok(())
}
```

```text
Configured
```

### `dotenv.load`

Read the specified regular file with a 1 MiB limit. Reject a final symbolic link, special file, directory or invalid UTF-8. Parse the entire document using `dotenv.parse`. Reading settings does not change the process environment.

### `dotenv.lookup`

Look up one valid name in the inherited UTF-8 environment, then in the provided map. An inherited empty value overrides the file. Return `none()` for an invalid name or a missing setting. Use `map_get` directly when a process override is undesirable.
