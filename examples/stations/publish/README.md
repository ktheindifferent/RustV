# Publish station readings

[main.rv](main.rv) coordinates workers and a writer with bounded
in-flight data. [The manifest](RustV.toml) selects the local network
and readings packages. [main_test.rv](main_test.rv) checks publication.
