# Station client

[main.rv](main.rv) imports one `station` module under an alias and
retains the other module's name. Compare [the manifest](RustV.toml)
with the [report package](../report/README.md) to see which dependencies
are declared. [main_test.rv](main_test.rv) checks the client.
