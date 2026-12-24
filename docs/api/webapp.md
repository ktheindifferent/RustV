# Route requests and decode form data

Use `std webapp` to handle request data without opening a socket. The same code runs in a native server, a synchronous module and a browser. The [HTTP server](http.md#dispatch-a-request) connects this module to actual connections. [HTML](html.md) renders the same [forms](forms.md) as a Lantern panel.

## Match a path and build a link

A literal segment wins over a named capture, which wins over a tail. Given both `/post/new` and `/post/:id`, a request for `/post/new` always asks for the literal route, even when its method differs. Register routes once and reuse the table.

```rustv playground
use std webapp as w;

fn main() -> result<unit> {
    let routes = w.router([
        w.Route("read","GET","/post/:id"),
        w.Route("write","POST","/post/:id"),
        w.Route("new","GET","/post/new"),
        w.Route("assets","GET","/files/*path")
    ])?;
    let path = "/post/winter%20sun";
    print(text_join(w.segments(path)?," / "));
    let hit = w.dispatch(routes,"HEAD",path)?;
    print(hit.name + " " + w.parameter(hit,"id")?);
    print(w.build_path(routes,hit.name,hit.params)?);
    print(text_join(hit.allowed,", "));
    let files = w.dispatch(routes,"GET","/files/red/fox.png")?;
    print(w.parameter(files,"path")?);
    ok(())
}
```

```text
post / winter sun
read winter sun
/post/winter%20sun
GET, HEAD, OPTIONS, POST
red/fox.png
```

### `webapp.Route`

Declare a name, method and pattern. Names and captures start with an ASCII letter or underscore, followed by letters, digits, underscores or hyphens, up to 128 bytes. A method contains 1 to 32 uppercase ASCII letters, digits or hyphens.

### `webapp.router`

Check up to 4,096 declarations. Start each pattern with `/`. Write `:name` for one segment and a final `*name` for zero or more segments. Percent-encode literal leading colons or stars. Repeated route names, repeated captures and indistinguishable patterns for a method are errors. An exact end takes priority over an empty tail.

### `webapp.segments`

Split an absolute path before decoding each segment once. The root gives an empty list. Reject queries, fragments, empty segments, dot segments, encoded separators, backslashes, ASCII controls, malformed escapes and invalid UTF-8. The encoded path can contain up to 8,192 bytes and 128 segments. A plus sign stays a plus sign.

### `webapp.dispatch`

Look up a method and path without its query string. An invalid path or method is an error. Otherwise inspect `status`. A successful match has `Found`, a route name and decoded parameters. The other outcomes are `NotFound`, `MethodNotAllowed` and `Options`. A GET route supplies a HEAD fallback. Explicit HEAD and OPTIONS routes win over these defaults. The sorted `allowed` list includes the defaults.

### `webapp.parameter`

Return a decoded capture or an error for an unknown name. A tail joins decoded segments with slashes.

### `webapp.build_path`

Generate an escaped path from a name and parameter map. Supply exactly the expected keys. A slash can separate tail segments. Building a path reserved for a different route returns an error.

## Keep repeated query values

Query strings omit the leading question mark. Each pair preserves its position, including repeated keys. The [form encoding rules](https://url.spec.whatwg.org/#urlencoded-parsing) use a plus for a space. This decoder also rejects malformed escapes and invalid UTF-8.

```rustv playground
use std webapp as w;
use std forms as f;

fn main() -> result<unit> {
    let pairs = w.query("tag=sun&tag=sea&title=A+%2B+B")?;
    print(text_join(w.values(pairs,"tag")," / "));
    print(option_unwrap_or(w.single(pairs,"title")?,""));
    print(w.encode_query(pairs)?);
    let order = f.create([f.input("name","Name","",40), f.toggle("rush","Rush",true)])?;
    let sent = w.bind_form(order,"name=Jo+Lee")?;
    print(w.encode_form(sent)?);
    ok(())
}
```

```text
sun / sea
A + B
tag=sun&tag=sea&title=A+%2B+B
name=Jo+Lee
```

### `webapp.query`

Decode up to 1 MiB and 4,096 pairs. Ignore empty entries between ampersands. A key without an equals sign has an empty value.

### `webapp.values`

Collect every value associated with a key in order.

### `webapp.single`

Return `none()` when absent and `some(value)` for one occurrence. A duplicate gives an error.

### `webapp.encode_query`

Encode ordered pairs for a query or a UTF-8 URL-encoded form body. Apply the same size and count limits as `query`.

### `webapp.bind_form`

Decode a body and [bind](forms.md#read-a-complete-submission) the fields. Reject unknown, duplicate or disabled fields. A well-formed submission can still need corrections. Check `forms.valid` before committing.

### `webapp.encode_form`

Encode a valid form in declaration order, omitting disabled fields and unchecked boxes.

## Choose a representation

Use media ranges to choose a format, then check whether a client already has that representation or only needs part of it.

Header readers accept up to 8,192 bytes, including surrounding whitespace. Only spaces and horizontal tabs count as optional whitespace. Remove the line ending before passing a field value. Whitespace inside a quoted media parameter is part of its value.

```rustv playground
use std webapp as w;

fn main() -> result<unit> {
    let offers = ["text/html","application/json"];
    let chosen = w.negotiate("text/*;q=0.3, application/json",offers)?;
    print(option_unwrap_or(chosen,"unavailable"));
    print(w.content_type("TEXT/plain; charset=UTF-8")?);
    let part = w.byte_range("bytes=-3",10);
    print(f"{part.start}..{part.end}");
    print(if w.etag_matches("W/\"a\"","\"a\"",false) { "cached" } else { "send" });
    ok(())
}
```

```text
application/json
text/plain
7..10
cached
```

### `webapp.content_type`

Read a concrete media type and subtype, lowercased. The optional charset must be UTF-8. Other parameters are outside this text reader.

### `webapp.negotiate`

Select a server offer using an Accept header. Use concrete types, `type/*` or `*/*` with optional `q` weights from zero to one with at most three fractional digits. Match media parameters such as `format=flowed` on the offer. Quoted values can contain separators. Charset comparisons ignore case. The [most specific matching range](https://www.rfc-editor.org/rfc/rfc9110.html#section-12.5.1) sets an offer's weight. Break ties between offers in server order. An empty header accepts all. Zero weights exclude offers. Return `none()` if none qualify. Accept up to 256 ranges and 256 offers.

### `webapp.byte_range`

Parse a [single byte range](https://www.rfc-editor.org/rfc/rfc9110.html#section-14.1.2) against a representation length. The result uses an exclusive `end`. A valid range outside a nonempty representation is `Unsatisfiable`. Serve the entire representation for empty data, multiple ranges, unknown units or malformed syntax.

### `webapp.etag_matches`

Compare a list of entity tags with a single quoted tag. Set `strong` to reject matches involving weak tags. A wildcard matches an existing representation. Invalid input gives `false`.
