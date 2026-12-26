# Local projects and workspaces

[group.rs](group.rs) reads workspace members and coordinates commands
across their independent package graphs. [tree.rs](tree.rs) presents the
local imports that source resolution actually visits. A membership entry
alone adds no import. See [workspace tests](../../tests/compiler/workspaces.py)
and [project context](../../PROJECT-CONTEXT/projects.md).
