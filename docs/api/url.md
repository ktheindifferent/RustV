# Parse and resolve URLs

Keep addresses as `url.Value` while resolving relative references. Encode each path segment separately before joining a path. Send the final string with the [HTTP client](http.md).

## Build a URL from a path segment

A trailing slash makes the base a directory. The slash in `July/August` is part of a single name, so encode it before resolving the relative URL. The sample produces `https://example.org/data/July%2FAugust`.

```rustv playground
use std url;

fn main() -> result<unit> {
    let base = url.parse("https://example.org/data/")?;
    let name = url.segment("July/August");
    let next = url.resolve(base, name)?;
    print(url.text(next));
    if let some(domain) = url.host(next) { print(domain); }
    print(url.decode_segment(name)?);
    return ok(());
}
```

```text
https://example.org/data/July%2FAugust
example.org
July/August
```

### `url.parse`

Parse an absolute URL into a reusable value. Relative input needs a base and will produce a parse error here. Parsing runs locally without DNS in native programs, compiled WebAssembly and the playground.

For HTTP, HTTPS, WS, WSS, FTP and file URLs, parsing normalizes domain names using [Unicode 18 IDNA](https://www.unicode.org/reports/tr46/) and canonicalizes numeric hosts. For example, `https://bücher.example:443/` becomes `https://xn--bcher-kva.example/`. Malformed `xn--` labels return an error. Each label that requires Punycode can have up to 1,000 normalized Unicode scalar values and up to 2,000 encoded bytes after `xn--`. Both limits apply when reading a Unicode label or its ASCII spelling. URL hosts accept some abbreviated, hexadecimal and octal IPv4 spellings. Use [`url.ip`](#read-a-numeric-address) when you need a strict numeric literal.

### `url.resolve`

Resolve a relative or absolute reference against a parsed base. An absolute target can change the origin. An invalid reference or a base that cannot resolve it returns an error.

### `url.text`

Serialize a parsed URL to its normalized text form, including any query and fragment. Parsing can normalize the original spelling. Equality compares all normalized components. For example, `https://EXAMPLE.org:443` and `https://example.org/` compare equal, while an empty query and a missing query differ.

### `url.host`

Return the host portion without the port, or `none()` for a URL without a host.

## Work with one path segment

The two segment operations work in native programs, [embedded modules](../embedded.md#scope), compiled WebAssembly and the playground. The embedded subset also includes `url.ip`.

```rustv playground
use std url;

fn main() -> result<unit> {
    print(url.segment("tea + coffee/雪"));
    print(url.decode_segment("tea+coffee%2F%E9%9B%AA")?);
    return ok(());
}
```

```text
tea%20%2B%20coffee%2F%E9%9B%AA
tea+coffee/雪
```

### `url.segment`

Percent-encode the UTF-8 bytes of one path component. ASCII letters, digits and the four characters `-`, `.`, `_` and tilde pass through. Spaces become `%20`.

### `url.decode_segment`

Decode one layer of percent escapes, preserving literal plus signs. For example, `%252F` becomes `%2F`. Each percent sign needs two ASCII hex digits. Malformed escapes return `invalid percent-encoding`. If all escapes are valid but the decoded bytes are invalid UTF-8, the error is `URI component is not valid UTF-8`.

## Follow a pagination link

Resolve a continuation relative to the current page, then check it against the original API prefix. The query changes from `page=1` to `page=2`.

```rustv playground
use std url;

fn main() -> result<unit> {
    let api = "https://example.org/v1";
    let page = "https://example.org/v1/items?page=1";
    print(url.scoped(api, page, "?page=2")?);
    return ok(());
}
```

```text
https://example.org/v1/items?page=2
```

### `url.scoped`

Resolve a target and require the result to stay within the HTTP or HTTPS base origin and path prefix. The prefix must end at a path boundary. Credentials, fragments and encoded slash, backslash or percent characters in the resulting path cause an error. The check applies after resolving the target. Percent escapes in the query do not affect the path check.

## Read a numeric address

An address literal has a canonical spelling and a sequence of bytes. This example compresses an IPv6 address and prints an IPv4 address in network byte order. It performs no network requests.

[Embedded modules](../embedded.md#scope) can use `url.ip` and `url.Ip` directly. To use the example in a synchronous module, omit the encoding import and print `v4.text` instead of calling `encoding.hex`.

```rustv playground
use std url;
use std encoding;

fn main() {
    if let some(v6) = url.ip("2001:0DB8:0:0:0:0:0:1") { print(v6.text); }
    if let some(v4) = url.ip("192.0.2.10") { print(encoding.hex(v4.octets)); }
}
```

```text
2001:db8::1
c000020a
```

### `url.ip`

Parse a bare IPv4 or IPv6 literal into an optional [`url.Ip`](../api-types.md#urlip). Hostnames, ports, brackets, zone identifiers and surrounding whitespace give `none()`. When sorting numeric addresses, compare the version first and then the octets.

## Check a CIDR block

A CIDR prefix fixes the first bits of an address. In a `/26` IPv4
block the remaining six bits give 64 addresses. This example prints
`192.0.2.128` and `192.0.2.191`, then confirms that the block
contains the entire smaller `/28`.

```rustv playground
use std url;

fn main() -> result<unit> {
    let net = option_ok_or(url.network("192.0.2.173/26"), "invalid block")?;
    let part = option_ok_or(url.network("192.0.2.160/28"), "invalid subnet")?;
    print(net.first.text);
    print(net.last.text);
    if url.contains_network(net, part) && url.contains_ip(net, part.address) {
        print("included");
    }
    return ok(());
}
```

```text
192.0.2.128
192.0.2.191
included
```

### `url.network`

Parse a numeric address, a slash and a decimal prefix into an optional
[`url.Network`](../api-types.md#urlnetwork). IPv4 accepts one or two
digits from 0 through 32. IPv6 accepts one to three digits from 0
through 128. Leading zeroes in the prefix are decimal. `text` keeps
the supplied address in canonical form. Use `first.text` and `prefix`
for the network base. Missing prefixes, ports and whitespace return
`none()`.

### `url.contains_ip`

`url.contains_ip(network, address)` tests an `Ip` against all addresses
in a block, including both endpoints. A zero prefix matches every address
in its family. An IPv4-mapped IPv6 address belongs to the IPv6 family.

### `url.contains_network`

`url.contains_network(outer, inner)` returns true when the two networks
have the same address family and every address in `inner` belongs to
`outer`. Equal blocks contain one another.
