# HTTP transport

Outgoing requests, connection state, listening sockets and server execution connect
[the RustV http sources](../../../core/http/README.md) to the native SDK.

- [`http_client.rs`](http_client.rs)
- [`http_connection.rs`](http_connection.rs)
- [`http_listener.rs`](http_listener.rs)
- [`http_server.rs`](http_server.rs)

See [the http API](../../../docs/api/http.md) for caller-visible
behavior and [the adapter index](../README.md) for shared build inputs.
