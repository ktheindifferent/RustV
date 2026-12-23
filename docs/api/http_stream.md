# Frame HTTP requests and streamed replies

Use `std http_stream` to process one HTTP/1.1 exchange per connection. The codec works on bytes in the Playground. In an application, [http.serve_streams](http.md#stream-a-response) handles the network, deadlines, HEAD requests and connection cleanup.

## Read a request

This example splits a chunk boundary between two reads. Keep the decoder state between reads. The handler sees a complete request with a bounded binary body.

```rustv playground
use std http_stream as wire;
use std encoding;

fn main() -> result<unit> {
    let mut state = wire.decoder(4096)?;
    let first = b"POST /note?new HTTP/1.1\r\nHost: desk\r\nTransfer-Encoding: chunked\r\n\r\n3\r";
    for packet in [first,b"\npen\r\n0\r\nX-Count: 1\r\n\r\n"] {
        match wire.feed(state,packet) {
            ok(next) { state = next; }
            err(code) { return err(f"HTTP error {code}"); }
        }
    }
    let some(req) = wire.request(state) else { return err("short request"); };
    print(f"{req.method} {req.path} {req.query}");
    print(option_unwrap_or(wire.header(req,"Host"),""));
    print(encoding.text(req.body)?);
    let (_,count) = wire.trailers(req)[0];
    print(count);
    let get = wire.parse(b"GET / HTTP/1.1\r\nHost: desk\r\nX-Tag: a\r\nX-Tag: b\r\n\r\n",0)?;
    print(text_join(wire.headers(get,"x-tag")," / "));
    ok(())
}
```

```text
POST /note new
desk
pen
1
a / b
```

### `http_stream.decoder`

Set a body limit of 0 through 16 MiB. Zero permits only empty bodies. The request line and header section together can use 32 KiB. Individual lines can use 8 KiB before CRLF. The decoder accepts up to 100 header fields with ASCII values and field names of at most 128 bytes.

### `http_stream.feed`

Advance the decoder with a byte fragment. On failure discard the decoder and close the connection. The error is an HTTP status. Codes include 400 for malformed syntax or extra bytes, 413 for excess content or framing, 414 for a long start line, 417 for Expect, 431 for field limits, 501 for unsupported transfer codings or upgrades and 505 for another HTTP version.

Supply an origin path with optional query, or `OPTIONS *`. Exactly one Host is required. Use a DNS name, IPv4 address or bracketed IPv6 address, optionally with a port. For a nonempty body use one Content-Length or a single [chunked transfer coding](https://www.rfc-editor.org/rfc/rfc9112.html#section-7.1). Repeated lengths, simultaneous length and transfer coding, bare LF and folded lines fail. Chunk lines may include extensions. The decoder allows 65,536 data chunks, 1,024 bytes per size line and 1 MiB of chunk framing in total.

### `http_stream.request`

Return `none()` until the message is complete. A closed socket with an unfinished request is an error. The method keeps its case. The path and query retain percent escapes. Use [webapp](webapp.md) to dispatch before decoding individual path components. The body excludes transfer framing and retains any content encoding.

### `http_stream.parse`

Parse one complete message and return a text error on failure or incomplete input. A second request in the same buffer fails. Use `feed` to obtain numeric error codes.

### `http_stream.header`

Look up the first header by ASCII case-insensitive name. A present empty value returns `some("")`.

### `http_stream.headers`

Collect every matching header in arrival order. Check the count before using a field that must appear only once.

### `http_stream.trailers`

Read the separate trailing fields of a chunked body as lowercase names and trimmed values. Up to 32 fields in 32 KiB are allowed. Only `X-` fields, Digest, Content-Digest and Repr-Digest are accepted. Treat these as unverified metadata. They never replace earlier headers.

## Write replies

A fixed reply is ready in one call to `start`. To stream, send the head first. Wait for each write to finish before preparing the next chunk. Send the final marker only after successful delivery.

```rustv playground
use std http_stream as wire;
use std bytes as buf;

fn main() -> result<unit> {
    let fixed = wire.reply(200,"text/plain",b"ready")?;
    let fields = wire.with_header(fixed,"Cache-Control","no-store")?;
    let first = wire.start(fields,false,0)?;
    if buf.ends_with(first,b"\r\n\r\nready") { print("ready"); }
    let response = wire.stream(200,"text/plain")?;
    if wire.streaming(response) {
        let header = wire.start(response,false,0)?;
        let body = buf.concat(wire.chunk(b"yes")?,wire.finish());
        if buf.ends_with(header,b"chunked\r\n\r\n") && body == b"3\r\nyes\r\n0\r\n\r\n" {
            print("chunked");
        }
    }
    if wire.streaming(wire.events()?) { print("events"); }
    ok(())
}
```

```text
ready
chunked
events
```

### `http_stream.reply`

Build a final response with a status from 200 through 599, a media type and up to 16 MiB of bytes. Statuses 204, 205 and 304 require an empty body.

### `http_stream.stream`

Start a chunked response. Choose a final status that allows a body and supply the media type.

### `http_stream.events`

Prepare a 200 response with UTF-8 `text/event-stream` and `Cache-Control: no-cache`. Produce [sse.block](sse.md#send-a-sequence) bytes for each event. Return a fixed 204 reply to stop browser reconnection.

### `http_stream.streaming`

Report whether a reply expects chunks. The server also checks the request method before running a producer.

### `http_stream.with_header`

Append a field in order. Supply an ASCII token as the name and a printable ASCII value, optionally with horizontal tabs. Up to 96 custom fields fit within a 32 KiB header budget. The codec controls Date, Content-Type, framing and connection headers.

### `http_stream.start`

Encode the start line, Date from Unix seconds in UTC, Connection close, media type, custom fields and framing. A fixed response includes its body. Pass `true` for [HEAD](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.3.2) and send only this result, including for a streamed reply.

### `http_stream.chunk`

Frame 1 byte through 1 MiB of binary data with a hexadecimal size and CRLF. Use this only when writing the wire bytes yourself. The server frames producer output for you.

### `http_stream.finish`

Return the terminal zero chunk and blank line. An interrupted response must end without this marker.

## Set connection limits

A service pairs two callbacks. The first decides the status and headers for a completed request. The second supplies raw body chunks for that same request.

```rustv playground
use std http_stream as wire;

fn main() -> result<unit> {
    let limits = wire.Limits(4,0,5000,5000,30000);
    let counts = wire.Summary(1,1,0,0,0);
    let service = wire.Service(|req| wire.events(),|req,index| {
        if index == 0 { return ok(some(b"data: hello\n\n")); }
        ok(none())
    });
    let request = wire.parse(b"GET / HTTP/1.1\r\nHost: lab\r\n\r\n",limits.max_body)?;
    let respond = service.respond;
    let produce = service.produce;
    if wire.streaming(respond(request)?) && is_some(produce(request,0)?) {
        print(f"{counts.completed} complete");
    }
    ok(())
}
```

```text
1 complete
```

### `http_stream.Limits`

Supply a worker count from 1 to 128, maximum request body bytes from 0 to 16 MiB, then milliseconds for the whole request read, each write and the entire exchange. Each timeout must be between 1 and 86,400,000. Choose the body limit and concurrency together to bound memory.

### `http_stream.Service`

Pass a response callback and a chunk producer. Both can capture application state. The producer receives a zero-based index. Return `ok(some(data))` for a nonempty chunk, `ok(none())` on completion or an error to stop midstream. A producer can block on a channel, wait for the next measurement or read from a file. Concurrent requests can interleave calls. Make shared resources safe for concurrent access.

### `http_stream.Summary`

Construct or compare the counts returned by the server. Each accepted connection ends as completed, rejected during parsing or read, failed during handling or delivery, or cancelled on shutdown. An application response such as 404 counts as completed if successfully sent.
