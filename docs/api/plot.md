# Plot sampled signals

Use `std plot` to draw a sensor reading, an audio channel or a training curve. The library returns pixel coordinates for your renderer. Sample indices run from left to right and row zero is the top of the plot. Store time stamps separately if you need them for labels.

## Draw a trace

A plot may contain more samples than screen columns. The projection retains each column's first observation, low and high values and last observation in their original order. Here all five values share one column. A dropped observation starts a new line at sample 3.

```rustv playground
use std plot as p;

fn main() -> result<unit> {
    let line = p.trace([0f64,4f64,1f64,3f64,0f64],[3])?;
    let all = p.window(p.length(line),0,5)?;
    let scale = p.linear(0f64,4f64)?;
    let path = p.project(line,all,scale,1,41)?;
    for point in path {
        let action = if point.start { "move" } else { "line" };
        print(f"{action} {point.x} {point.y}");
    }
    if p.sample(line,1) == some(4f64) { print("peak at sample 1"); }
    ok(())
}
```

```text
move 0 40
line 0 0
line 0 30
move 0 10
line 0 40
peak at sample 1
```

### `plot.trace`

Supply 1 to 16,777,216 finite values. Pass `[]` for a continuous recording. Otherwise give strictly increasing indices where a new segment starts. Each index must be after the first sample and before the end. A break costs no extra sample.

### `plot.length`

Return the number of samples. Use the same total when creating a window.

### `plot.sample`

Look up an original value by index. An index past the end gives `none()`. This works even when the screen projection omits that index.

### `plot.window`

Give the total count, first visible sample and number of visible samples. The end index is exclusive. Empty or out-of-bounds windows return an error.

### `plot.linear`

Create a linear vertical axis from two increasing finite bounds. Values can cross zero.

### `plot.project`

Return points relative to the plot origin. Draw a segment from the previous point unless `start` is true. Draw a dot for a single-sample segment. Off-scale readings pin to the nearest edge and set `clipped`. The raw `value` is preserved. Log scales require positive visible readings.

Both dimensions must be between 1 and 65,536 pixels. The window total must equal the trace length. A continuous trace emits at most four points per column. An additional break inside a column opens a new group. Projection stops with an error above 1,048,576 output points.

## Inspect and move a window

Use the original window for every event during one drag. Otherwise the same motion is applied repeatedly. A pointer at x = 50 below selects sample 80 before and after zooming.

```rustv playground
use std plot as p;

fn main() -> result<unit> {
    let w = p.window(200,60,41)?;
    let zoomed = p.zoom(w,101,50,21)?;
    let moved = p.pan(zoomed,101,50,100)?;
    let right = p.shift(moved,true,5);
    let range = p.select(right,101,75,25)?;
    if p.index_at(zoomed,101,50) == some(80) && p.column(w,101,80) == some(50) {
        print(f"{zoomed.first} {moved.first} {right.first} {range.count}");
    }
    ok(())
}
```

```text
70 60 65 11
```

### `plot.index_at`

Read the nearest sample index under a pixel. Exactly halfway between two samples selects the later sample. A single pixel selects the middle index rounded down. An invalid width or x returns `none()`.

### `plot.column`

Locate a visible index. A singleton window places its sample at the middle pixel rounded down. Indices outside the window and invalid widths return `none()`. Multiple indices can share one pixel.

### `plot.zoom`

Set a new sample count around the sample under the pointer. If that sample cannot stay fixed, the window stops at the nearest end of the recording. The desired count must fit the trace.

### `plot.pan`

Drag from the first pixel to the second. Dragging the graph to the right reveals earlier samples. Pan preserves the number of visible samples.

### `plot.shift`

Advance toward the end with `true` or the start with `false`. A large shift stops at the boundary. Use it for page keys and step buttons.

### `plot.select`

Select the samples under both endpoints and all samples between. A reversed drag gives the same result. A click can select a single sample.

## Read a logarithmic scale

Show three decades from 1 to 1,000 by placing a mark at each power of ten. Checking the cursor against the inverse mapping makes the same scale useful for drawing and inspection.

```rustv playground
use std plot as p;

fn main() -> result<unit> {
    let axis = p.logarithmic(1f64,1000f64)?;
    for mark in p.marks(axis,301,3)? {
        print(int_text(mark.pixel));
    }
    let some(value) = p.value_at(axis,301,100) else { return err("no row"); };
    if p.row(axis,301,value) == some(100) { print("cursor matched"); }
    ok(())
}
```

```text
300
200
100
0
cursor matched
```

### `plot.logarithmic`

Create a base-ten log axis. Both bounds must be finite, positive and increasing. Bounds that have indistinguishable logarithms return an error.

### `plot.marks`

Divide the scale into equal intervals in display space. The list includes both endpoints, ordered from low to high. Request 1 to 256 divisions and fewer divisions than pixels. If adjacent labels would have the same numeric value, request fewer divisions.

### `plot.value_at`

Convert a pixel row to a reading. The top row gives the upper bound and the bottom row the lower bound. A one-pixel height gives the midpoint in scale space. An invalid height or row gives `none()`.

### `plot.row`

Find the nearest row for an in-range value. An invalid height, a nonfinite value or a value outside the scale gives `none()`.

## Measure a signal and find triggers

Use the original samples to compute statistics or trigger a display. The projection may hide intermediate crossings.

```rustv playground
use std plot as p;

fn main() -> result<unit> {
    let line = p.trace([-2f64,2f64,-0.2f64,0.1f64,-1f64,1f64],[])?;
    let all = p.window(6,0,6)?;
    let s = p.summarize(line,all)?;
    let axis = p.fit(line,all,0.25f64)?;
    let hits = p.crossings(line,all,0f64,1f64,true)?;
    if axis.low == -3f64 && axis.high == 3f64 {
        print(f"min {s.minimum} max {s.maximum}");
        print(f"triggers {list_len(hits)}");
    }
    ok(())
}
```

```text
min 0 max 1
triggers 2
```

### `plot.summarize`

Compute the count, minimum and maximum values with their first indices, mean, root mean square and population standard deviation. Every visible sample has the same weight. Gaps contain no observations. Scaling and compensated addition keep large readings from overflowing the sum of squares.

### `plot.fit`

Pad the visible range on both sides by a fraction between zero and one. A constant signal receives at least five percent of its magnitude as padding. An all-zero signal uses −1 to 1. If padding would overflow a finite endpoint, keep that endpoint.

### `plot.crossings`

Find rising (`true`) or falling (`false`) crossings of a finite level. For a rising trigger, first arm at or below `level - hysteresis`. Fire on a step from below the level to the level or above. A falling trigger reverses both rules. Zero hysteresis allows every crossing. A break resets the trigger. The returned position interpolates between two adjacent sample indices. Invalid thresholds, negative hysteresis and more than 1,048,576 hits return an error.
