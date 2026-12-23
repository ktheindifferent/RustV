# Lay out a responsive view

Use `std layout` for integer rectangles in logical pixels. Lay out nested panels from the outside in. Use the same rectangles to draw and hit-test controls. Zero-size rectangles are valid and contain no points.

## Split a toolbar

A fixed button takes 32 pixels. The search box has a minimum and a maximum. The last track gets the rest. When an item reaches its maximum, the other flexible tracks share any space left over.

```rustv playground
use std layout as l;

fn main() -> result<unit> {
    let page = l.Rect(0,0,320,180);
    let inside = l.inset(page,8,8,8,8)?;
    let parts = l.rows(inside,[l.fixed(32),l.flex(40,1)],6)?;
    let tracks = [l.fixed(32),l.Track(80,120,2),l.flex(20,1)];
    let widths = l.sizes(parts[0].width,tracks,4)?;
    let tools = l.columns(parts[0],tracks,4)?;
    print(f"search width {widths[1]}, next x {tools[2].x}");
    print(f"content {parts[1].width} by {parts[1].height}");
    ok(())
}
```

```text
search width 120, next x 168
content 304 by 126
```

### `layout.Rect`

Describe a rectangle by left, top, width and height. The constructor stores the coordinates as supplied. Call `valid` before using untrusted dimensions.

### `layout.Track`

Set the minimum, maximum and growth weight of a row or column. A positive weight receives a share of spare pixels up to the maximum.

### `layout.inset`

Remove the given left, top, right and bottom margins. Reject a rectangle with overflowing edges or margins that would cross.

### `layout.fixed`

Create a track with equal minimum and maximum and no share of additional space.

### `layout.flex`

Create a track with a minimum in pixels, no upper bound and the given weight. Use `layout.Track(minimum, maximum, weight)` for a capped track.

### `layout.sizes`

Reserve gaps and minima, then split the remainder in proportion to weights. Assign whole pixels by rounding cumulative shares down. Weight zero keeps the minimum. Unallocatable space remains at the end. Reject conflicting limits, insufficient space, arithmetic overflow or more than 4,096 tracks.

### `layout.rows`

Stack full-width rectangles vertically from the top, with a gap only between tracks.

### `layout.columns`

Arrange full-height rectangles horizontally from the left. Recompute rows and columns after a resize.

## Place cards and tags

Use a grid for equal cells. Inside a cell, center an image, align a badge against one edge or wrap tags across lines of different heights.

```rustv playground
use std layout as l;

fn main() -> result<unit> {
    let area = l.Rect(0,0,204,124);
    let tracks = [l.flex(0,1);2];
    let cards = l.grid(area,tracks,tracks,4,4)?;
    let icon = l.fit(cards[0],l.Size(16,9))?;
    let badge = l.place(cards[1],l.Size(24,15),l.Align::End,l.Align::Start)?;
    let tags = l.wrap(cards[2],[l.Size(56,12),l.Size(50,12)],4,2)?;
    print(f"image {icon.width} by {icon.height}, badge at {badge.x}");
    print(f"second tag at {tags[1].x},{tags[1].y}");
    ok(())
}
```

```text
image 100 by 56, badge at 180
second tag at 0,78
```

### `layout.Size`

Pair a width and height in pixels for use with `place`, `fit` or `wrap`.

### `layout.grid`

Divide both dimensions and return a flat list of cells in row-major order. Limit the result to 1,048,576 cells.

### `layout.fit`

Center an image inside the box. Use the largest scale that fits both axes, then round down to whole pixels. For example, an 11 by 12 image fits a 10 by 10 box at 9 by 10. Both input image dimensions must be positive.

### `layout.place`

Place a given size at the start, center or end of each axis. Reject an item that cannot fit. A centered item leaves any odd extra pixel on the right or bottom.

### `layout.wrap`

Pack items from left to right. Start a new line below the tallest item of the current row if the next item would exceed the width. Reject an item that would exceed the container.

## Pick the topmost control

The right and bottom edges are exclusive. Items can share an edge without competing for a click.

```rustv playground
use std layout as l;

fn main() -> result<unit> {
    let base = l.Rect(0,0,80,40);
    let menu = l.Rect(30,15,80,40);
    let clip = option_ok_or(l.intersect(base,menu),"no overlap")?;
    let index = option_ok_or(l.hit([base,menu],30,15),"miss")?;
    print(f"valid {l.valid(menu)}, overlap {clip.width} by {clip.height}");
    print(f"picked {index}, right edge {l.contains(base,80,15)}");
    ok(())
}
```

```text
valid true, overlap 50 by 25
picked 1, right edge false
```

### `layout.valid`

Check that both exclusive edges fit in `int`.

### `layout.contains`

Test a position against both half-open axes of a valid rectangle. Invalid rectangles always miss.

### `layout.hit`

Search in reverse paint order, returning the last matching index or `none()`.

### `layout.intersect`

Find the common rectangle of two valid inputs. Return `none()` for an empty intersection, including two boxes that only touch at an edge.

## Scroll through a million records

Keep a scroll offset in pixels. Compute visible rows only, even when the underlying source is very large. The first and last rows can be partly clipped.

```rustv playground
use std layout as l;

fn main() -> result<unit> {
    let viewport = l.Rect(10,8,160,40);
    let count = 1000000;
    let view = l.scroll(viewport.height,count,16,9)?;
    let rows = l.visible_rows(viewport,count,16,view.offset)?;
    let row = option_ok_or(l.row_at(viewport,count,16,view.offset,12,15),"miss")?;
    let next = l.reveal(viewport.height,count,16,view.offset,20)?;
    print(f"{list_len(rows)} rows, {rows[0].clipped} pixels hidden");
    print(f"picked {row}, reveal row 20 at offset {next.offset}");
    ok(())
}
```

```text
4 rows, 9 pixels hidden
picked 1, reveal row 20 at offset 296
```

### `layout.scroll`

Clamp the requested offset. Return a half-open range of row indices and a pixel offset inside the first row. A positive stride is the full height of one row. Reject a total content height that overflows.

### `layout.visible_rows`

Return clipped bounds and the source index of each visible row, with a maximum of 1,048,576 visible rows. Skip the leading `clipped` pixels when drawing the first row.

### `layout.row_at`

Find a row in constant time. Invalid geometry, an outside point and blank space after the last row have no index.

### `layout.reveal`

Scroll just far enough to bring a given row fully into view. Align the top of a row taller than the viewport with the top of the viewport. Reject a missing index.
