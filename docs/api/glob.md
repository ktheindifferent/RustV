# Match and discover paths

Use a pattern to select paths on disk or test a slash-separated name already in memory. For metadata and directory operations see [filesystem access](fs.md).

## Collect matches or stop at the first

From the repository root this prints the number of example programs, then the first matching name if one exists. Stream a large directory with repeated calls to `glob.next`.

```rustv
use std glob;

fn main() -> result<unit> {
    let files = glob.paths("examples/*.rv")?;
    print(int_text(list_len(files)));
    let matches = glob.open("examples/*.rv")?;
    if let some(first) = glob.next(matches)? { print(path_text(first)?); }
    return ok(());
}
```

### `glob.paths`

Collect every filesystem match into a list. No matches give an empty list. Invalid patterns and traversal failures return errors.

### `glob.open`

Start a filesystem glob and return a cursor over the matches. Pattern syntax errors surface here. File access errors can occur later while advancing.

Within a filename, `?` consumes one Unicode character and `*` consumes zero or more. Use `[a-z]` for a range, `[!0-9]` to exclude digits or `[?]` for a literal question mark. The matcher includes hidden files. A pattern that starts with a literal dot can also match `.` and `..`.

A complete `**` component can cross directories. Use `src/**/*.rv` for files directly in `src` or below it. A final `**` lists directories. A trailing separator also limits results to directories. The search follows directory links. Use [directory_tree](directory_tree.md) for bounded batches without following links.

### `glob.next`

Advance the shared cursor by one path. Entries are sorted by native name within each directory. At the end the result is `ok(none())`. All copies stay exhausted and release the stored pattern when the last pending entry is consumed. Propagate traversal errors before testing the option. If you handle an error and continue, the cursor can still visit other directories.

## Filter a list of names

Use a complete `**` segment to cross directory boundaries. This example prints only `src/ui/view.rv`.

```rustv
use std glob;

fn main() {
    for name in ["src/ui/view.rv", "src/ui/view.txt", "tests/view.rv"] {
        if glob.matches_segments("src/**/*.rv", name) { print(name); }
    }
}
```

### `glob.matches_segments`

Match a slash-separated path in memory without touching the filesystem. A slashless pattern can match any component. A pattern containing a slash matches the whole path. Within one component `?` consumes one byte and `*` consumes zero or more bytes.
