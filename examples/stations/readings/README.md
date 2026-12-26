# Validate a reading

[lib.rv](lib.rv) defines the `station` reading type and validation
functions. [The report manifest](../report/RustV.toml) imports this
package as `sensors` so it can coexist with the network's `station` module.
