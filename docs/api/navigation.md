# Route across weighted terrain

Use `std navigation` for movement, line of sight and turn budgets on a rectangular [grid](grid.md). Choose a single route for a click or build one field that can guide a crowd. Try [Night Ferry](../../examples/lantern/night_ferry.rv) with Lantern. Click to set a course, press Space to head for the cheapest unlit buoy or press R to restart. A [recorded crossing](../../examples/lantern/night_ferry.json) plays through the win.

## Sail around deep water

Each cell contains an entry weight. A straight step costs ten times the destination weight. A diagonal costs fourteen times the destination weight and requires both adjoining side cells to be passable. Here the direct route would cost 90. A four-step detour costs 40. A unit with 20 points can reach three cells including the start.

```rustv playground
use std grid;
use std navigation as nav;

fn main() -> result<unit> {
    let map = grid.from_rows([[1,8,1],[1,1,1]])?;
    let sea = nav.terrain(map,false)?;
    let ship = grid.Cell(0,0);
    let port = grid.Cell(2,0);
    let points = nav.reachable(sea,ship,20)?;
    let path = option_ok_or(nav.astar(sea,ship,port)?,"no course")?;
    let fuel = nav.cost(sea,path.cells)?;
    print(f"{list_len(points)} cells in range");
    print(f"{list_len(path.cells)-1} steps, {fuel} fuel");
    ok(())
}
```

```text
3 cells in range
4 steps, 40 fuel
```

### `navigation.terrain`

Validate and snapshot a nonempty board of at most 1,048,576 cells. Zero marks a wall. Passable weights range from one to 1,000,000. Set `diagonal` to true for eight directions.

### `navigation.astar`

Find a minimum-cost route including both endpoints. Blocked or out-of-range endpoints are errors. A disconnected goal gives `none()`. The start alone costs zero. Equal search priorities favor the lower row-major index.

### `navigation.cost`

Check each step of a nonempty path and sum entry costs. Reject blocked cells, jumps, stationary steps, forbidden diagonals and overflow. The starting cell is free.

### `navigation.reachable`

Return cells in row-major order whose cheapest trip from a passable start costs at most the budget. Include the start even for a zero budget.

## Guide a crowd toward several exits

One reverse search can steer many actors. Costs still apply to the cell an actor enters. The center cell below is two steps from both exits. Reaching the left exit costs extra.

```rustv playground
use std grid;
use std navigation as nav;

fn main() -> result<unit> {
    let hall = nav.terrain(grid.from_rows([[4,1,1,1,1]])?,false)?;
    let center = grid.Cell(2,0);
    let exits = nav.field(hall,[grid.Cell(0,0),grid.Cell(4,0)])?;
    let price = option_ok_or(nav.distance(exits,center),"no exit")?;
    let next = option_ok_or(nav.next_step(exits,center),"no step")?;
    let path = option_ok_or(nav.route(exits,center),"no route")?;
    print(f"move to {next.x}, cost {price} across {list_len(path.cells)} cells");
    ok(())
}
```

```text
move to 3, cost 20 across 3 cells
```

### `navigation.field`

Compute the minimum forward cost and next cell toward any listed goal from every reachable cell. Supply at least one goal. Repeated goals are harmless. All goals must be passable. Rebuild after a terrain change.

### `navigation.distance`

Look up the remaining cost in constant time. Goals cost zero. Walls, out-of-range cells and unreachable cells give `none()`.

### `navigation.next_step`

Look up the next cell in constant time. Return `none()` when already at a goal or when there is no route.

### `navigation.route`

Follow next steps to a goal. The optional result includes the starting cell, the chosen goal and the total cost. An unreachable origin has no route.

## Reveal the edge of a wall

Sight uses the segment between cell centers. Touching a wall at a corner blocks the ray even on a map with diagonal movement. A visible wall can hide the tile behind it.

```rustv playground
use std grid;
use std navigation as nav;

fn main() -> result<unit> {
    let area = nav.terrain(grid.from_rows([[1,1,0,1],[1,1,1,1]])?,true)?;
    let eye = grid.Cell(0,0);
    let far = grid.Cell(3,0);
    let wall = option_ok_or(nav.first_wall(area,eye,far)?,"no wall")?;
    let seen = nav.visible(area,eye,4)?;
    print(f"wall {wall.x} visible {seen.cells[2]}");
    print(f"behind wall {seen.cells[3]}, clear {nav.line_clear(area,eye,far)}");
    ok(())
}
```

```text
wall 2 visible true
behind wall false, clear false
```

### `navigation.first_wall`

Return the first wall touched, or `none()` if clear. An exact corner tests the horizontal step before the vertical step. The origin must be open and the destination must be inside the board.

### `navigation.line_clear`

Check that both endpoints are passable and the ray touches no walls. This test ignores weights and allowed movement directions.

### `navigation.visible`

Make a Boolean grid of cells in a circular radius from a passable origin, including the first visible wall along each ray. The maximum radius is 256. A zero radius reveals only the origin.

## Leave room for a large actor

A radius-one actor needs all nine cells around its center, including the center itself. Plan on the reduced terrain, keep the original cost and use the shorter waypoint list to animate the move.

```rustv playground
use std grid;
use std navigation as nav;

fn main() -> result<unit> {
    let board = grid.from_cells(5,[1; 15])?;
    let area = nav.clearance(nav.terrain(board,false)?,1);
    let start = grid.Cell(1,1);
    let path = option_ok_or(nav.astar(area,start,grid.Cell(3,1))?,"no room")?;
    let stops = nav.waypoints(area,path.cells)?;
    print(f"edge fits {nav.walkable(area,grid.Cell(0,1))}");
    print(f"{list_len(stops)} waypoints, cost {path.cost}");
    ok(())
}
```

```text
edge fits false
2 waypoints, cost 20
```

### `navigation.clearance`

Block centers whose square footprint would overlap a wall or the exterior. Keep the original weights at the remaining centers. The operation takes time proportional to the area of the board.

### `navigation.walkable`

Check bounds and passability at a center.

### `navigation.waypoints`

Validate the original path. Skip intermediate cells while the line from the last retained point stays clear. Use the result for steering. Straight segments can cross expensive terrain and span multiple tiles, so preserve the route for charging movement points.
