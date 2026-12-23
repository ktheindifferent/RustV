# Browse a virtual table

Keep the records in your application and give `std datagrid` a count. It stores column geometry and a few positions. A million rows and a dozen rows take the same space in the widget. Only fetch or format the interval reported by `window`. Read positions in display order and use your own identifier to keep a pinned item across a sort or a filter.

[Signal Desk](../../examples/lantern/signal_desk.rv) combines a search form, a table, a detail chart and CSV clipboard support. Use [Lantern](lantern.md#browse-a-table) to supply input and draw the result or drive the grid with [UI events](ui.md) without a window.

## Format visible rows

Give every column a [track](layout.md). This example uses a fixed index and a flexible value. The head consumes one row. A 16-pixel scrollbar strip is always reserved at the right, so adding records never changes the column widths.

```rustv playground
use std datagrid as d;
use std layout as l;

fn main() -> result<unit> {
    let columns = [d.Column("Row",l.fixed(84),false),d.Column("Value",l.flex(50,1),true)];
    let grid = d.create(l.Rect(10,20,300,100),25,columns,1000000)?;
    let end = d.offset(grid,1000000);
    let view = d.window(end);
    let heads = d.headers(end);
    let fields = d.columns(end);
    let name = fields[1].title;
    let width = heads[1].width;
    print(f"{name} column, {width} pixels");
    for i in view.first..view.end { print(int_text(i)); }
    ok(())
}
```

```text
Value column, 200 pixels
999997
999998
999999
```

### `datagrid.Column`

Supply a title, a layout track and whether the user can sort by this column. Include room for the heading and an indicator.

### `datagrid.create`

Supply a valid rectangle, a common height for headers and body rows, 1 to 256 columns and a row count. Use a height of at least two pixels and leave room for the heading and one complete row. Reject tracks that do not fit and zero-width columns. A zero row count is valid. The new grid starts without focus or selection.

### `datagrid.columns`

Return the column descriptions in display order.

### `datagrid.headers`

Return the header rectangles, one per column. Fixed tracks may leave unused space at the right. Column widths stay the same down the table.

### `datagrid.window`

Return the visible interval `first..end`, dimensions and scrollbar geometry. Rows start at zero. Bottom padding below the last complete row never receives a hit. The thumb fills its track when all rows fit.

### `datagrid.offset`

Move a given row to the top where possible. Clamp the position so a full last page remains visible. Moving the viewport explicitly cancels pointer capture.

## Move a selection

A selection is a rectangle with a fixed anchor and a moving end. The active end determines what Enter opens. In a clipboard handler iterate the row interval, take the matching column slice and give it to [csv.row](csv.md). Keep a separate limit on how much data to copy when the source can be very large.

```rustv playground
use std datagrid as d;
use std layout as l;
use std ui;

fn main() -> result<unit> {
    let fields = [d.Column("Time",l.flex(48,1),false),d.Column("Depth",l.flex(48,1),false)];
    let grid = d.create(l.Rect(0,0,200,96),24,fields,40)?;
    let start = d.select(d.focus(grid,true),d.Cell(2,0),false)?;
    let block = d.select(start,d.Cell(4,1),true)?;
    let area = option_ok_or(d.selected(block),"empty selection")?;
    let next = d.step(block,ui.key(ui.Key::Enter));
    let open = option_ok_or(d.opened(next),"nothing opened")?;
    let here = option_ok_or(d.active(next),"no active cell")?;
    print(f"{d.includes(area,d.Cell(3,0))}");
    print(f"{open == here && d.focused(next)}");
    print(f"{is_none(d.active(d.clear(next)))}");
    ok(())
}
```

```text
true
true
true
```

### `datagrid.Cell`

Identify a row and column, both zero based. These are display coordinates. Check them against the current record order before using them as indices.

### `datagrid.select`

Select a cell and reveal it. Pass true to extend from the previous anchor. Without an anchor, either choice selects a single cell. Reject a position outside the dataset.

### `datagrid.selected`

Read the selected rectangle. The end positions are exclusive even when the user drags left or up.

### `datagrid.includes`

Check whether a selection contains the given cell.

### `datagrid.active`

Return the moving end of the selection. It can be outside the viewport after a scroll.

### `datagrid.clear`

Drop the selection and cancel capture. Keep keyboard focus, sort order and scroll position.

### `datagrid.focus`

Set keyboard focus and release any pointer capture. Blurring a grid preserves its selection.

### `datagrid.focused`

Check whether keyboard commands apply to this grid.

### `datagrid.opened`

Read the Enter or Space action for this step. Without a selection, the first press selects the top left visible cell. Handle an action before delivering another event.

## Drag and scroll

A press selects a cell. Drag over other cells to extend the rectangle. Dragging the thumb scrolls without changing the active item. Clicking the track outside the thumb moves a page. Watch for the end of capture even when the pointer leaves the table.

```rustv playground
use std datagrid as d;
use std layout as l;
use std ui;

fn main() -> result<unit> {
    let cols = [d.Column("Message",l.flex(72,1),true)];
    let grid = d.create(l.Rect(8,8,240,100),25,cols,300)?;
    let press = d.step(grid,ui.pointer(22,36,true,true,false));
    let end = d.step(press,ui.pointer(22,80,false,false,true));
    print(f"{d.captured(press) && !d.captured(end)}");
    print(f"{d.hovered(end) == d.hit(end,22,80)}");
    let cell = option_ok_or(d.bounds(end,d.Cell(1,0)),"cell hidden")?;
    print(int_text(cell.y));
    let next = d.page(end,true,false);
    let back = d.scroll(next,false,1);
    let short = d.resize(back,l.Rect(0,0,230,100),25,4)?;
    print(int_text(d.window(short).first));
    ok(())
}
```

```text
true
true
58
1
```

### `datagrid.step`

Process one UI event. Press inside to focus or outside to blur. Feed held and release samples while dragging. Escape clears the selection and cancels capture. Arrow keys move the active cell. Home and End move along a row. Set the event's `word` flag to jump to an edge and `shift` to extend. The All key selects the full table. Tab and Shift+Tab traverse cells and leave focus at either end. Empty grids retain focus until explicitly blurred.

### `datagrid.hit`

Return the displayed cell at this point. Headers, empty space, the track and the right and bottom edges return none.

### `datagrid.bounds`

Return the pixel rectangle for a visible data cell. A cell outside the viewport or dataset has no box.

### `datagrid.hovered`

Read the data cell beneath the latest pointer sample.

### `datagrid.captured`

Check for a heading press, range drag or captured scrollbar thumb.

### `datagrid.page`

Move the selection and viewport by one screen of complete rows. The first flag chooses forward or backward, the second extends a selection. Stop at the first or last row.

### `datagrid.scroll`

Move the viewport by a row count, down for true and up for false. Use this when adapting a custom scroll control. The selection stays in place.

### `datagrid.resize`

Recompute the geometry and clamp the viewport after a size or count change. Cancel capture. A selection that no longer fits is cleared. Clear it explicitly if surviving positions refer to different records.

## Apply an ordering

Press and release on the same sortable header to cycle through ascending, descending and source order. A focused cell also accepts Control+Space. The table records a request. Reorder the data or query the backing store only when that request changes.

```rustv playground
use std datagrid as d;
use std layout as l;

fn main() -> result<unit> {
    let column = d.Column("Score",l.flex(88,1),true);
    let grid = d.create(l.Rect(0,0,180,96),24,[column],3)?;
    let high = d.sort(grid,some(d.Sort(0,true)))?;
    let by = option_ok_or(d.sorting(high),"no order")?;
    let names = ["Ana","Bea","Sam"];
    for i in d.order([7,9,9],by.descending) { print(names[i]); }
    ok(())
}
```

```text
Bea
Sam
Ana
```

### `datagrid.Sort`

Supply a column index and a descending flag. Use none for source order.

### `datagrid.sort`

Request an order explicitly. Reject unknown or unsortable columns. Changing the sort key or direction clears the selection and returns to the first page.

### `datagrid.sorting`

Read the current sort request. When using a row index, derive every new permutation from the same source order to keep ties predictable.

### `datagrid.order`

Return the permutation of input positions for ascending or descending keys. Keys must implement `ord`. Ties keep their input order in both directions. This optional helper sorts all keys in memory. Use a backing index instead for an unbounded source.
