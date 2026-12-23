# Read and write server-sent events

Use `std sse` for UTF-8 [event streams](https://html.spec.whatwg.org/multipage/server-sent-events.html#event-stream-interpretation). The decoder accepts arbitrary byte fragments. For a network client see [HTTP event streams](http.md#read-an-event-stream).

## Send a sequence

A blank line ends an event. A message can have several lines of data. The decoder joins them with a newline. An empty kind means the default `message` event.

```rustv playground
use std sse;

fn main() -> result<unit> {
    let start = sse.decoder(1024,"")?;
    let packet = sse.encode([sse.Event("reading","blue\n7","a1")])?;
    let batch = sse.feed(start,packet)?;
    let event = batch.events[0];
    print(f"{event.kind} {event.id}");
    print(event.data);
    let more = sse.feed(batch.next,sse.block("","ready",none())?)?;
    let last = more.events[0];
    print(f"{last.kind} {last.data} {last.id}");
    ok(())
}
```

```text
reading a1
blue
7
message ready a1
```

### `sse.Event`

Construct an event from its kind, data and ID. The encoder writes an explicit ID for each event, including an empty ID to reset it.

### `sse.encode`

Concatenate up to 16,384 complete events into at most 4 MiB of UTF-8. Each encoded event fits in 1 MiB and at most 4,096 nonblank lines.

### `sse.block`

Encode a single event. Pass `none()` for the ID to inherit the previous one or `some("")` to clear it. Data line breaks normalize to LF. Event kinds and IDs must each fit on one line. IDs can contain up to 8,192 bytes and exclude NUL.

### `sse.decoder`

Start a decoder with an event byte limit from 1 through 1,048,576. Supply the last committed ID for a resumed connection. An empty string starts fresh. The initial ID must fit the byte limit.

### `sse.feed`

Read up to 4 MiB and return `next` with zero or more `events`. Carry `next` into the following call. A single leading UTF-8 byte order mark is ignored. CR, LF and CRLF delimit lines, including across chunks. Invalid UTF-8 uses the replacement character. The event limit counts the wire bytes between line endings, including comments and unknown fields. Each event can contain at most 4,096 nonblank lines. A read can return up to 16,384 events with a combined 16 MiB of kind, ID and data text.

## Resume an interrupted connection

Keep the most recent completed ID. If a connection ends in the middle of a message, drop its partial state before starting the next response.

```rustv playground
use std sse;

fn main() -> result<unit> {
    let state = sse.decoder(512,"a1")?;
    let alive = sse.feed(state,sse.comment("heartbeat")?)?;
    let wait = sse.feed(alive.next,sse.retry(1500)?)?;
    let first = sse.feed(wait.next,b"id: a2\r\ndata: green\r")?;
    let rest = sse.feed(first.next,b"\n\r\nid: a3\ndata: incom")?;
    let resume = sse.restart(rest.next);
    print(rest.events[0].data);
    print(sse.last_id(resume));
    print(int_text(option_unwrap_or(sse.retry_ms(resume),0)));
    ok(())
}
```

```text
green
a2
1500
```

### `sse.last_id`

Read the ID committed by the last blank line. A block with just an ID can update it without dispatching any data. An ID field containing NUL is ignored.

### `sse.restart`

Discard the unfinished block and reset the initial byte order mark and line handling. Carry over the committed ID and latest valid retry interval.

### `sse.comment`

Encode a single-line comment followed by a blank line. It can act as a heartbeat between events.

### `sse.retry`

Encode a retry delay from 0 to 2,147,483,647 milliseconds.

### `sse.retry_ms`

Read the optional delay from a completed `retry` line. Empty, non-decimal and out-of-range values are ignored. Choose a reconnect policy in the caller. The decoder performs no waiting or I/O.
