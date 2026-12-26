# Directory guide checks

Run `make check-layout` in a Git checkout to check that each tracked
directory has a readable, nonempty `README.md`. The checker also looks
for exactly one relative link per module guide in [the API index](../../docs/api/README.md).
Stage new source files and their guides together before running it.

[guides.rv](guides.rv) interprets index paths. [main.rv](main.rv)
reads tracked guides from the working tree. [tests.rv](tests.rv)
covers nested directories, gitlinks, malformed paths and link matching.
A submodule is an entry in its parent repository. Its own source tree
is maintained separately.
