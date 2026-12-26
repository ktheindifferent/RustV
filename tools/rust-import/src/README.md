# Native import translation

[main.rs](main.rs) dispatches commands. [manifest.rs](manifest.rs) and
[imports.rs](imports.rs) resolve source inputs. [control.rs](control.rs)
and [iteration.rs](iteration.rs) handle control flow. Use
[the control-flow tests](../../../tests/interop/rust_import_control.py)
to check changes before using the translator in an SDL build.
