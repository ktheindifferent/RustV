# Simulate rigid bodies in two dimensions

Use `std physics` for small games that need moving discs and boxes, rotating platforms, sensors or joints. A world is a value. Keep each returned world and you can also keep earlier ones for undo, tests or replay. [Tide Pool](../lantern.md#bank-a-pearl-through-the-reefs) uses the same simulation for its aiming guide and its playable levels.

All positions are centers. Use consistent units for size and distance, seconds for time and radians for angles. A positive turn takes the positive x-axis toward the positive y-axis. In Lantern’s screen coordinates that looks clockwise.

## Move a body on a fixed clock

The world divides the supplied time into fixed ticks. Here a disc travels at ten units per second. After two and a half ticks, it has moved through two complete ticks and saved half a tick for the next call.

```rustv playground
use std physics as p;

fn main() -> result<unit> {
    let zero = p.Point(0f64, 0f64);
    let mut world = p.world(zero, 100)?;
    let mut ball = p.disc(7, zero, 1f64, 2f64)?;
    ball.velocity = p.Point(10f64, 0f64);
    world = p.insert(world, ball)?;
    world = p.advance(world, 0.025f64)?;
    let mut current = option_ok_or(p.body(world, 7), "missing ball")?;
    print(f"{p.ticks(world)} ticks plus {p.alpha(world):.1}");
    print(f"x {current.position.x:.2}");
    current.velocity = zero;
    world = p.update(world, current)?;
    let before = list_len(p.bodies(world));
    world = p.remove(world, 7)?;
    print(f"{before} body, then {list_len(p.bodies(world))}");
    ok(())
}
```

```text
2 ticks plus 0.5
x 0.20
1 body, then 0
```

### `physics.Point`

Store two `f64` coordinates. Points also represent directions, velocities and impulses. Use `math.widen` for a Lantern coordinate and `math.narrow` to draw the result.

### `physics.world`

Start with a gravity vector and 10 through 240 ticks per second. The world holds at most 4,096 bodies and 4,096 joints. A higher rate helps resolve fast motion. Choose sizes and speeds so the scene fits comfortably within the [body limits](../api-types.md#physicsbody).

### `physics.disc`

Make a disc from an integer ID, center, radius and mass. Zero mass gives a static body. Positive mass gives a dynamic body that responds to gravity and impacts. Both half sizes equal the radius. Initial velocity, spin, drag and bounce are zero. Friction starts at 0.5.

### `physics.insert`

Check and add a new body. IDs must be unique. Body order follows increasing ID, so building the same scene in a different order keeps the solver order stable.

### `physics.advance`

Simulate a finite interval of 0 to 0.25 seconds and replace the list of contact events. Longer intervals can be split across calls. The solver updates dynamic velocities from gravity and drag, then moves bodies and resolves contacts and joints. It limits travel per subdivision to half the smaller half-size, including the rotational speed of a box corner. If a tick would require more than 32 subdivisions, the call fails. Increase the rate, reduce speed or use a cast for a projectile.

A subdivision allows 1,048,576 candidate comparisons along the horizontal axis and 8,192 touching pairs. One advance can emit up to 32,768 changes. This discrete solver approximates rigid motion. For a guaranteed check along one straight path against the current scene, use [a cast](#aim-through-a-scene).

### `physics.ticks`

Count completed simulation ticks. All subdivisions of the same tick share its number.

### `physics.alpha`

Read the unconsumed fraction of the next tick, between zero inclusive and one exclusive. Use this fraction to interpolate between saved poses for rendering.

### `physics.body`

Look up an ID. An absent body gives `none()`.

### `physics.bodies`

Read all bodies in ID order. Useful for drawing a frame or saving positions before a step.

### `physics.update`

Replace an existing body with the same ID. Validate mass, motion, dimensions, material and all numeric limits. Use this to change velocity, teleport or change collision masks. Contacts are sampled on simulation steps.

### `physics.remove`

Delete one body, its attached joints and its active contacts. Each removed contact appends an end event. An unknown ID returns an error.

## Turn a box with an impulse

The impulse points right but acts below the center. The box gains a negative spin. Transform an attachment between local and world coordinates to find its velocity.

```rustv playground
use std physics as p;

fn main() -> result<unit> {
    let center = p.Point(8f64, 4f64);
    let b = p.block(1, center, 4f64, 2f64, 3f64)?;
    let w = p.insert(p.world(p.Point(0f64, 0f64), 60)?, b)?;
    let edge = p.to_world(b, p.Point(0f64, 1f64));
    let moved = p.impulse(w, 1, p.Point(3f64, 0f64), edge)?;
    let box_now = option_ok_or(p.body(moved, 1), "missing box")?;
    let local = p.to_local(box_now, edge);
    let speed = p.velocity_at(box_now, edge);
    print(f"{list_len(p.corners(box_now)?)} corners, spin {box_now.spin:.1}");
    print(f"at y {local.y:.1} speed {speed.x:.1}");
    ok(())
}
```

```text
4 corners, spin -0.6
at y 1.0 speed 1.6
```

### `physics.block`

Make a box from an ID, center, full width, full height and mass. Its initial angle is zero. Both circles and boxes can move as kinematic bodies by setting `motion` to `physics.Motion::Kinematic` on a zero-mass body. They follow the prescribed linear and angular velocities during each step.

### `physics.corners`

Get the four rotated vertices of a box in perimeter order. The first is the local corner with both coordinates negative. A disc returns an error.

### `physics.to_world`

Rotate a local attachment by the body angle and add its center.

### `physics.to_local`

Subtract the center and apply the inverse rotation. Store this local offset if the attachment should follow the body.

### `physics.impulse`

Apply an instantaneous change of momentum to a dynamic body at a world-space point. A central impulse changes only linear velocity. An off-center impulse also changes spin according to the shape’s moment of inertia, unless rotation is locked.

### `physics.velocity_at`

Read world velocity at a point. A rotating body’s rim can move even when its center is still.

## Detect a crossing between frames

The disc crosses the entire gate in a single tick. The gate observes the disc but exerts no force. The world records both boundaries, even though no contact remains at the end of the tick.

```rustv playground
use std physics as p;

fn main() -> result<unit> {
    let z = p.Point(0f64, 0f64);
    let mut gate = p.block(1, z, 0.02f64, 4f64, 0f64)?;
    gate.sensor = true;
    let mut ball = p.disc(2, p.Point(-1f64, 0f64), 0.25f64, 1f64)?;
    ball.velocity = p.Point(120f64, 0f64);
    let w = p.insert(p.insert(p.world(z, 60)?, gate)?, ball)?;
    let next = p.advance(w, 1f64 / 60f64)?;
    for e in p.events(next) {
        let kind = if e.phase == p.Phase::Begin { "enter" } else { "exit" };
        print(f"tick {e.tick} {kind} {e.contact.a} {e.contact.b}");
    }
    let end = option_ok_or(p.body(next, 2), "missing ball")?;
    print(f"{list_len(p.contacts(next))} active, speed {end.velocity.x:.0}");
    ok(())
}
```

```text
tick 1 enter 1 2
tick 1 exit 1 2
0 active, speed 120
```

### `physics.events`

Read begin and end events in simulation order since the start of the most recent `advance`. A persistent contact produces one begin. End events carry the last contact. Consume events before calling `advance` again, including an advance of zero seconds.

### `physics.contacts`

Read contacts from the last subdivision in ascending ID-pair order. The normal points from the lower ID to the higher ID. The reported point is the midpoint of a touching edge or the individual contact point. Depth measures penetration before positional correction. Impulse sums the nonnegative normal impulses on the pair.

Both bodies must include the other’s layer in their mask. Two static solids skip collision response and reporting. A sensor on either side enables reporting without response. Set a body’s mask to zero to ignore all simulation contacts.

## Aim through a scene

Shoot a disc of radius one toward a wall whose near face is at x = 9. Its center stops at x = 8. Compare a geometry-only test with a lookup of all bodies covering the impact point.

```rustv playground
use std physics as p;

fn main() -> result<unit> {
    let z = p.Point(0f64, 0f64);
    let mut wall = p.block(3, p.Point(10f64, 0f64), 2f64, 6f64, 0f64)?;
    wall.layer = 2;
    let w = p.insert(p.world(z, 60)?, wall)?;
    let path = p.cast(w, z, p.Point(20f64, 0f64), 1f64, 2, none())?;
    let hit = option_ok_or(path, "miss")?;
    let ball = p.disc(4, hit.center, 1f64, 1f64)?;
    let overlap = option_ok_or(p.contact(ball, wall)?, "no contact")?;
    let ids = p.query(w, hit.point, 0f64, 2)?;
    print(f"body {ids[0]} at {hit.fraction:.1} of the path");
    print(f"center {hit.center.x:.0} face {hit.point.x:.0} depth {overlap.depth:.0}");
    ok(())
}
```

```text
body 3 at 0.4 of the path
center 8 face 9 depth 0
```

### `physics.cast`

Sweep a point (zero radius) or a disc along the closed segment against the current poses. Include bodies whose layer shares any bit with the supplied mask. Optionally skip one body by ID. The result gives the nearest hit, breaking equal times by lower ID, or `none()`. A starting overlap has fraction zero. The normal points out of the hit surface. Box corners use circular arcs for a nonzero radius.

### `physics.contact`

Check two body shapes directly, independent of layer and mask settings. Touching counts. The normal points from the first argument to the second, and the impulse is zero. Containment returns the distance needed to move the shapes apart along the reported normal.

### `physics.query`

Read matching IDs in increasing order for a point or a disc overlap. Like `cast`, this includes sensors, filters on the body’s layer and ignores its simulation mask.

## Connect two bodies

Attach a weight to an anchor. Use a distance constraint to hold the centers apart. A positive frequency makes a spring. Setting the length to zero joins the local attachment points in both directions.

```rustv playground
use std physics as p;

fn main() -> result<unit> {
    let z = p.Point(0f64, 0f64);
    let mut w = p.world(z, 60)?;
    w = p.insert(w, p.disc(1, z, 0.2f64, 0f64)?)?;
    w = p.insert(w, p.disc(2, p.Point(3f64, 0f64), 0.5f64, 1f64)?)?;
    let rod = p.Joint(10, 1, 2, z, z, 3f64, 0f64, 0f64);
    w = p.connect(w, rod)?;
    print(f"{list_len(p.joints(w))} joint");
    w = p.disconnect(w, 10)?;
    print(f"{list_len(p.joints(w))} joints, {list_len(p.bodies(w))} bodies");
    ok(())
}
```

```text
1 joint
0 joints, 2 bodies
```

### `physics.Joint`

Supply a joint ID, two different body IDs, an attachment offset in each local frame, rest length, frequency in hertz and damping ratio. Use frequency zero for a rigid constraint. A spring accepts frequencies from 0.0001 through half the world rate and damping ratios from zero through ten. A ratio of one gives critical damping for an isolated linear spring.

### `physics.connect`

Attach a joint to two existing bodies. Joint IDs must be unique within the joint list. Connected bodies still collide when their masks allow it. Use layers if the two shapes must pass through each other.

### `physics.joints`

List active joints in increasing ID order.

### `physics.disconnect`

Delete a joint without changing either body’s motion. An unknown joint ID gives an error.
