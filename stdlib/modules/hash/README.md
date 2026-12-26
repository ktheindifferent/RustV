# Digest adapters

Stream hashing and file input connect
[the RustV hash sources](../../../core/hash/README.md) to the native SDK.

- [Native comparison](hash_compare.rv) calls the SDK's AWS-LC provider. Both `hash.equal` and [HMAC verification](auth.rs) use this entry on native targets. The web build uses `constant_time_eq`.
- [`digest_stream.rs`](digest_stream.rs)
- [`sha256_stream.rs`](sha256_stream.rs)
- [`hash_files.rs`](hash_files.rs)

See [the hash API](../../../docs/api/hash.md) for caller-visible
behavior and [the adapter index](../README.md) for shared build inputs.
