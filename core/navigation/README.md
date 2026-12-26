# navigation

Route across weighted terrain. Import with `use std navigation;`.

[API guide](../../docs/api/navigation.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Sail around deep water | `navigation.terrain`, `navigation.astar`, `navigation.cost` |
| Guide a crowd toward several exits | `navigation.field`, `navigation.distance`, `navigation.next_step` |
| Reveal the edge of a wall | `navigation.first_wall`, `navigation.line_clear`, `navigation.visible` |
| Leave room for a large actor | `navigation.clearance`, `navigation.walkable`, `navigation.waypoints` |

## Source files

[`navigation.rv`](navigation.rv)

The [SDK adapter](../../stdlib/modules/navigation.rs) links the implementation to the native runtime.

## Tests

[`stdlib.navigation`](../../tests/contracts/stdlib/navigation.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.navigation --stage 2
```
