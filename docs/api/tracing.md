# Record events and spans

Import `use std tracing;` to make one-line JSON records for a log file, a
test or a collector. You choose where the lines go. Use [log](log.md)
for a short message on standard error with the current task identifier.

## Follow a request

Set a default level and override it for a target. A span represents one
operation. Give the next operation a larger identifier and pass the
parent span. Both events and spans carry a map of text fields.

```rustv playground
use std tracing;

fn write(option<text> line) {
    if let some(value) = line { print(value); }
}

fn main() -> result<unit> {
    let rules = tracing.filter("warn,store=info")?;
    let fields = map<text, text>();
    let request = tracing.span(1, none(), "store", "info", "load", 10, fields)?;
    write(tracing.open(rules, request));
    let work = tracing.span(2, some(request), "store::io", "info", "read", 11, fields)?;
    write(tracing.open(rules, work));
    if tracing.enabled(rules, "store::io", "info") {
        write(tracing.event(rules, some(work), "store::io", "info", "read a row", 12, fields)?);
    }
    let done = tracing.record(work, "rows", "1");
    write(tracing.close(rules, done, 13)?);
    write(tracing.close(rules, request, 14)?);
    ok(())
}
```

```text
{"kind":"open","at":10,"target":"store","level":"info","span":1,"parent":0,"name":"load","fields":{}}
{"kind":"open","at":11,"target":"store::io","level":"info","span":2,"parent":1,"name":"read","fields":{}}
{"kind":"event","at":12,"target":"store::io","level":"info","span":2,"message":"read a row","fields":{}}
{"kind":"close","at":13,"target":"store::io","level":"info","span":2,"parent":1,"name":"read","duration":2,"fields":{"rows":"1"}}
{"kind":"close","at":14,"target":"store","level":"info","span":1,"parent":0,"name":"load","duration":4,"fields":{}}
```

### `tracing.filter`

Use a comma-separated list of levels and `target=level` rules. The
levels from least to most verbose are `off`, `error`, `warn`, `info`,
`debug` and `trace`. Levels ignore ASCII case. The default is `info`.
The last rule for a given target wins. A target consists of nonempty
segments separated by `::` and excludes ASCII spaces, control characters,
commas and equals signs. Invalid rules return an error.

### `tracing.enabled`

Check before preparing expensive fields. Targets are case sensitive.
The longest matching target wins. For example, `store=debug` matches
`store` and `store::read` and leaves `storefront` at its own level.
An invalid target or event level returns false.

### `tracing.span`

Create a [span](../api-types.md#tracingspan) with a positive identifier,
optional parent, target, level, nonempty name, start time and initial
fields. Use unique increasing IDs within a trace. Choose one time unit
and clock for all records. Use monotonic milliseconds to time live work
or pass saved ticks for a replay. A child must start at or after its
parent and have a larger ID.

### `tracing.open`

Return an optional opening record. A root span uses parent ID zero.
A filtered message returns `none`. The caller retains the span and can
pass it to another task, including when the opening line is filtered.

### `tracing.event`

Record a message with its own target, level and fields. An event outside
a span uses ID zero. Invalid input, including a timestamp before the
enclosing span's start, returns an error. An enabled event yields one
JSON object without a trailing newline. Keys inside `fields` are sorted.
Filtering is independent of the parent span's level.

### `tracing.record`

Add or replace one field and return a new span. Earlier copies and
already emitted lines keep their original fields.

### `tracing.close`

Pass the finish time to obtain a closing record with a `duration` in
the same units. A finish before the start is an error. The application
decides when to close each span.

## Build records directly

Use the checked helpers for new data. These constructors also allow
trusted programs to restore previously validated records.

```rustv playground
use std tracing;

fn main() {
    let fields = map<text, text>();
    let rules = tracing.Filter("info", fields);
    let request = tracing.Span(7, 0, "store", "info", "scan", 42, fields);
    if let some(line) = tracing.open(rules, request) { print(line); }
}
```

```text
{"kind":"open","at":42,"target":"store","level":"info","span":7,"parent":0,"name":"scan","fields":{}}
```

### `tracing.Filter`

Supply the default level and a map of target overrides. See
[filter fields](../api-types.md#tracingfilter).

### `tracing.Span`

Supply both identifiers, target, level, name, start time and fields.
The constructor accepts raw values. Use `tracing.span` to validate
a parent's time and identifier.
