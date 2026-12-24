# Work with pen and pointer strokes

Use `std strokes` for drawing tools, handwriting input and gesture controls. One stroke runs from contact to release. End the stroke on cancellation, loss of focus or a change of pointer. Coordinates use your drawing units. The library has no device or window dependency.

## Measure a contact

Move along a path with a pause in the middle. At tick 6 the pen has stopped moving but is still touching the surface. The pressure halfway through the first segment is 0.50.

```rustv playground
use std strokes as s;

fn main() -> result<unit> {
    let start = s.Point(0f64,0f64,0.25f64,0);
    let mut pen = s.stroke([start])?;
    pen = s.append(pen,s.Point(3f64,4f64,0.75f64,4))?;
    pen = s.append(pen,s.Point(3f64,4f64,1f64,8))?;
    let edge = s.bounds(pen);
    print(f"{s.count(pen)} points, {s.length(pen):.1} units, {s.duration(pen)} ticks");
    print(f"Right {edge.right:.1}, bottom {edge.bottom:.1}");
    if let some(point) = s.at_distance(pen,2.5f64) {
        print(f"Pressure {point.pressure:.2} at tick {point.tick}");
    }
    if let some(point) = s.at_time(pen,6) {
        print(f"Paused at {point.x:.1}, {point.y:.1}");
    }
    ok(())
}
```

```text
3 points, 5.0 units, 8 ticks
Right 3.0, bottom 4.0
Pressure 0.50 at tick 2
Paused at 3.0, 4.0
```

### `strokes.Point`

Record `x` and `y` in the range −10¹² to 10¹² and `pressure` from 0 to 1. All three must be finite. Choose one time unit per stroke and use increasing or equal `tick` values. For a mouse, a constant pressure of 1 works. Validate the samples with `stroke` or `append`.

### `strokes.stroke`

Check 1 to 65,536 ordered samples and index their cumulative distances. Repeated positions are valid. A stationary point can carry a new pressure or timestamp.

### `strokes.append`

Return the extended stroke with updated distances and bounds. Retain the return value. An invalid sample, decreasing tick or full stroke returns an error.

### `strokes.count`

Return the number of recorded samples, including both endpoints.

### `strokes.bounds`

Return the smallest axis-aligned box containing the samples. Its width or height can be zero.

### `strokes.length`

Return the distance traveled along the polyline in drawing units.

### `strokes.duration`

Return the last tick minus the first. This includes pauses.

### `strokes.at_distance`

Search the cumulative distances and interpolate position, pressure and tick. Return `none` for a nonfinite or out-of-range distance. Distance zero selects the first point. A tie at a positive distance selects the last sample there. Interpolated times round to the nearest tick. An exact half tick rounds to the later tick, even when the span exceeds the integer precision of a floating-point value.

### `strokes.at_time`

Look up an absolute tick. Interpolate between neighboring samples and keep the exact requested tick. Return the last sample at a repeated tick or `none` outside the recorded time span.

## Prepare a drawing

Smooth and resize a line for a thumbnail, then find the closest point to an eraser. When the stroke leaves the drawing surface, draw each clipped piece separately.

```rustv playground
use std strokes as s;
use std math;

fn main() -> result<unit> {
    let samples = [for i in 0..5 {
        s.Point(10f64*math.real(i),12f64,0.5f64,i*10)
    }];
    let line = s.stroke(samples)?;
    let box = s.Bounds(10f64,0f64,30f64,24f64);
    let pieces = s.clip(line,box)?;
    let hit = s.nearest(pieces[0],15f64,16f64)?;
    print(f"Gap {hit.gap:.1}, tick {hit.point.tick}");

    let filtered = s.smooth(line,1)?;
    let tiny = s.fit(filtered,box)?;
    let short = s.simplify(tiny,0.1f64,0f64)?;
    let even = s.points(s.resample(short,3)?);
    print(f"Reduced to {s.count(short)} points");
    print(f"Columns {even[0].x:.1}, {even[1].x:.1}, {even[2].x:.1}");
    ok(())
}
```

```text
Gap 4.0, tick 15
Reduced to 2 points
Columns 10.0, 20.0, 30.0
```

### `strokes.Bounds`

Specify left, top, right and bottom in drawing units. `clip` and `fit` require positive width and height within the same coordinate limits as points.

### `strokes.points`

Get the current samples in drawing order.

### `strokes.smooth`

Apply zero to 32 passes. Each pass retains the endpoints and gives each interior point half its original weight plus one quarter from either neighbor. Ticks and pressure stay attached to the original samples.

### `strokes.fit`

Scale uniformly to fit inside the given box and center the result. A tap moves to the center. Pressure and tick values stay unchanged.

### `strokes.resample`

Produce 2 to 65,536 samples at equal distances along the original stroke. Keep both endpoints. For a stationary press use equal time intervals, or equal sample intervals if all ticks agree. Connecting a small number of samples can cut across corners.

### `strokes.simplify`

Reduce a polyline using a nonnegative distance tolerance and a nonnegative pressure scale. The algorithm retains the endpoints and splits a segment when a vertex lies too far away or its pressure difference times the scale exceeds the tolerance. Use a scale of zero to ignore pressure. After a bounded amount of work it keeps remaining vertices, so very irregular paths may stay long.

### `strokes.nearest`

Project the query onto the polyline. The result includes the interpolated point, segment, fraction along the segment, distance traveled and gap from the query. Compare the gap with an eraser radius to test a hit. Ties favor the first segment.

### `strokes.clip`

Return ordered fragments inside the closed rectangle. Compute intersections between samples and interpolate pressure and time there. A corner touch can be a single point. A stroke completely outside the box produces an empty list.
