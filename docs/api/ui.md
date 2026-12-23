# Build a point-and-click panel

Use `std ui` to connect [forms](forms.md) to [layout rectangles](layout.md). The panel owns one editable form and keeps track of focus, pointer capture and text selection. Each input produces a new panel. Supply events yourself or use [Lantern](lantern.md#edit-a-form-in-a-window) for input, clipboard actions and drawing.

Try the [Print Studio application](../../examples/lantern/print_studio.rv) with the Lantern SDK. It renders a live print proof, changes ink sets, validates an edition and saves it locally. The [recorded session](../../examples/lantern/print_studio.json) submits an empty title, fixes it, drags a slider and saves the result in isolated replay storage.

## Validate before saving

The order of the controls in `panel` determines tab order and paint order. Submitting an invalid form reveals the errors and focuses the first invalid field in schema order. A successful submit emits the name of the button. The application chooses when to persist and commit.

```rustv playground
use std ui;
use std layout as l;
use std forms as f;

fn main() -> result<unit> {
    let data = f.create([f.required(f.input("city","City","",24))])?;
    let entry = ui.control("city",l.Rect(0,0,160,60));
    let save = ui.submit("save","Save",l.Rect(0,64,100,28));
    let initial = ui.panel(data,[entry,save])?;
    let enter = ui.key(ui.Key::Enter);
    let invalid = ui.step(initial,enter)?;
    print(option_unwrap_or(ui.focused(invalid),"none"));
    let draft = ui.step(invalid,ui.typing("Oslo"))?;
    let ready = ui.step(draft,enter)?;
    let name = option_unwrap_or(ui.action(ready),"none");
    let value = f.value(ui.model(ready),"city")?;
    print(f"{name} {value}");
    ok(())
}
```

```text
city
save Oslo
```

### `ui.control`

Place a named form field in a rectangle. The field supplies the type, label, hint and validation rule.

### `ui.submit`

Create a button that submits the form before emitting its action. A panel accepts at most one such button. Enter uses it from a single-line editor or a panel without focus. In a memo press the word modifier with Enter to submit.

### `ui.panel`

Pair a form with controls. Include each field exactly once. Supply unique nonblank names, nonblank button captions and valid nonempty bounds. A button cannot share a name with a field. Disabled controls remain visible and skip focus.

### `ui.key`

Make a keyboard event. Set `shift` for reverse tab or extending selection, and `word` for word movement or erasure. `Key::All` selects all text. Pressing Escape releases capture and clears focus.

### `ui.step`

Apply one event. Tab cycles through active controls. Left and right move the caret or change a choice or slider. Up and down adjust numbers and sliders, change a choice or move between logical lines in a memo. Home and End move to the limits. Activate a button, toggle or choice with Space or Enter. Send printable characters in `committed`.

### `ui.focused`

Get the keyboard target, if any. Leaving an enabled field marks it as visited for validation.

### `ui.typing`

Make a text event for committed input. Editing replaces the selected range within the field's scalar limit. Single-line controls drop pasted newlines. Memos retain line breaks.

### `ui.action`

Read a button action immediately after `step`. The next step clears it, even for an idle event. A failed submit emits no action.

### `ui.model`

Read the current form. Use `forms.value`, `forms.issues` or `forms.pairs` to inspect its draft.

## Capture the pointer

A slider keeps moving after the pointer leaves its bounds. A button activates only if the release lands on the button that received the press. Send both edges in one sample for a fast tap.

```rustv playground
use std ui;
use std layout as l;
use std forms as f;

fn main() -> result<unit> {
    let data = f.create([f.slider("zoom","Zoom",0,0,100,5)])?;
    let mut items = ui.fields(data,[l.Rect(10,10,101,60)])?;
    push(items,ui.button("help","Help",l.Rect(10,76,100,26)));
    let start = ui.panel(data,items)?;
    let drag = ui.step(start,ui.pointer(60,30,true,true,false))?;
    let active = option_unwrap_or(ui.captured(drag),"-");
    let over = option_unwrap_or(ui.hovered(drag),"-");
    print(f"drag {active} over {over} at {ui.slider_position(drag,active)?}");
    let end = ui.step(drag,ui.pointer(200,30,false,false,true))?;
    let target = option_unwrap_or(ui.hit(end,20,80),"-");
    print(f"zoom {f.number(ui.model(end),active)?}, next {target}");
    ok(())
}
```

```text
drag zoom over zoom at 50
zoom 100, next help
```

### `ui.fields`

Combine a form and one rectangle per field in schema order. Append buttons or rearrange the returned list before constructing a panel.

### `ui.button`

Create a named action button. The application receives its name without validation or changes to the draft.

### `ui.pointer`

Make a pointer event with logical coordinates, press edge, held state and release edge. Set `inside` to false when outside the view. During a drag continue to send the nearest representable coordinates. For text controls set `caret` to the scalar index under the pointer.

### `ui.captured`

Read the pressed target. Capture ends on release, cancellation or a pointer sample with no edges and no button down.

### `ui.hovered`

Read the last active target under the pointer. Hover and capture may refer to different controls.

### `ui.hit`

Hit-test from the last painted rectangle toward the first. A disabled top control blocks controls underneath. Outside points have no target.

### `ui.slider_position`

Return the zero-based horizontal pixel of a slider thumb on the full control width. The first and last pixels represent the two endpoints. Thin controls can span many steps. Midpoint ties round upward.

## Show the selected text

The visible line and caret use [Unicode scalar offsets](editing.md). For a fixed-width font pass the available columns and rows, then use `line_index` to translate pointer coordinates back into the original text.

```rustv playground
use std ui;
use std forms as f;
use std layout as l;
use std editing;

fn main() -> result<unit> {
    let data = f.create([f.input("name","Name","Joséphine",30)])?;
    let p = ui.panel(data,[ui.control("name",l.Rect(0,0,120,60))])?;
    let end = ui.focus(p,some("name"))?;
    let mut move = ui.key(ui.Key::Left);
    move.shift = true;
    let draft = ui.step(end,move)?;
    let line = option_ok_or(ui.selection(draft),"no text")?;
    let shown = ui.lines(draft,"name",5,1)?;
    let at = option_ok_or(ui.line_index(shown,2,0),"empty")?;
    print(f"selected {editing.selected(line)}, column 2 at {at}");
    ok(())
}
```

```text
selected e, column 2 at 5
```

### `ui.focus`

Set an active target by name or use `none()` to clear it. Moving into a text control places the caret at the end. An unknown or disabled target gives an error.

### `ui.selection`

Return the focused `editing.Line` for text, integer, date and memo fields. A collapsed selection has equal anchor and caret. Other controls give `none()`.

### `ui.lines`

Return visible text, selection intervals and a relative caret for fixed-width drawing. Single-line fields scroll horizontally. Memos break at line endings and wrap by scalar count, keeping the caret row visible. Supply positive dimensions and at most 4,096 rows.

### `ui.line_index`

Map a visible column and row to the original scalar offset. Clamp to line ends. A row below the last visible line maps to its end. An empty list has no index.

## Replace the model or layout

Replace a model after saving or applying external validation. A resize can supply different rectangles with the same names. Revert always uses the last committed form values.

```rustv playground
use std ui;
use std layout as l;
use std forms as f;

fn main() -> result<unit> {
    let data = f.create([f.input("port","Port","Hilo",30)])?;
    let entry = ui.control("port",l.Rect(0,0,144,64));
    let undo = ui.reset("undo","Revert",l.Rect(0,68,144,30));
    let p = ui.panel(data,[entry,undo])?;
    let next = ui.replace(p,f.edit(data,"port","Lima")?,ui.controls(p))?;
    let tap = ui.pointer(20,80,true,false,true);
    let after = ui.step(next,tap)?;
    print(f.value(ui.model(after),"port")?);
    ok(())
}
```

```text
Hilo
```

### `ui.reset`

Create a button that restores saved values before emitting its action. The form's enabled states persist.

### `ui.replace`

Validate a replacement form and control list. Preserve focus by name if possible, clamp the selection to new text and clear hover, capture and action.

### `ui.controls`

Return the panel's current controls in paint order.

## Scroll a form

Use a view to keep actions fixed while scrolling the fields. The panel still owns the data and the tab order. Read it with `ui.view_panel` after each input. Give a field bounds in its own pane's content coordinates. Leave fixed controls out of every pane.

```rustv playground
use std ui;
use std layout as l;
use std forms as f;

fn main() -> result<unit> {
    let data = f.create([f.required(f.input("title", "Title", "", 30))])?;
    let p = ui.panel(data, [
        ui.control("title", l.Rect(8, 206, 148, 60)),
        ui.submit("save", "Save", l.Rect(10, 140, 120, 32))
    ])?;
    let body = ui.Pane("body", "", l.Rect(10, 10, 180, 120), l.Size(168, 276), ["title"]);
    let before = ui.view(p, [body])?;
    let press = ui.pointer(30, 150, true, false, true);
    let errors = ui.view_step(before, press)?;
    let place = option_ok_or(ui.viewport(errors, "body"), "missing pane")?;
    print(int_text(place.window.y));
    let draft = ui.view_step(errors, ui.typing("Weaving"))?;
    let ready = ui.view_step(draft, ui.key(ui.Key::Enter))?;
    let submitted = ui.view_panel(ready);
    print(option_unwrap_or(ui.action(submitted), "pending"));
    let stored = f.commit(ui.model(submitted))?;
    let updated = ui.view_replace(ready, stored, ui.controls(submitted), [body])?;
    let top = ui.view_move(updated, "body", 0, 0)?;
    let page = ui.view_page(top, false, false);
    let wheel = ui.view_scroll(page, 20, 50, false, true, 20);
    print(int_text(option_ok_or(ui.viewport(wheel, "body"), "pane")?.window.y));
    let again = ui.view_focus(wheel, some("title"))?;
    print(int_text(option_ok_or(ui.viewport(again, "body"), "pane")?.window.y));
    ok(())
}
```

```text
146
save
100
146
```

### `ui.Pane`

Give the pane a unique nonblank name, a parent name (`""` for the screen), outer bounds, a content size and the names of its controls. A child's outer bounds are relative to its parent's content. An overflowing axis reserves a 12-pixel scrollbar along the opposite edge. This can make a second scrollbar necessary. Leave at least 24 pixels of track length and one pixel of usable width and height.

### `ui.view`

Put a panel into up to 128 panes, at most 16 levels deep. List parents before children. Bounds and extents must be nonempty. Each control belongs to at most one pane. Contain controls and children in the specified content size. Keep sibling panes disjoint and leave their area clear of the parent's own controls. Overlapping controls in the same pane still follow panel paint order. Building the view clears pointer state and reveals the focused control.

### `ui.view_panel`

Get the current panel for `ui.model`, `ui.selection`, `ui.action` and the other panel queries. Use the view functions to step and hit test it in screen coordinates.

### `ui.viewport`

Look up a named pane. Read `window` for its offset and usable dimensions in content pixels, `limit` for the last legal offsets and `visible` for its clipped screen area. A completely hidden pane has an empty visible rectangle. An unknown name returns `none()`.

### `ui.view_move`

Set both offsets in one pane. Clamp them to its limits, discard the one-step action and cancel pointer capture. This works while a parent hides the pane.

### `ui.view_scroll`

Scroll under a screen point by a pixel distance. Set `horizontal` for horizontal movement or `back` for smaller offsets. Pass unused distance from the innermost pane to its parent until consumed or at the outer edge. A captured pointer blocks wheel movement.

### `ui.view_page`

Page by one usable width or height in the focused pane. At an edge try its parent. With no focused pane use the first scrollable root on that axis. Keyboard focus stays on its control.

### `ui.view_focus`

Focus an enabled control and scroll each containing pane enough to reveal it. For a control wider or taller than the visible space, align the start of that axis. Use `none()` to clear focus.

### `ui.view_replace`

Update the form, controls and panes. Preserve focus and clamp the text selection as in `ui.replace`. Restore pane offsets by name, clamp to the new sizes and clear capture. Call `ui.view_focus` to bring a moved control back into view.

## Connect a window

[Lantern](lantern.md#scroll-in-a-window) handles pointer coordinates, the clipboard, keyboard commands and rendering. A custom renderer can use the same clipped rectangles for painting and input. Here a horizontal scrollbar stays below a partly visible button.

```rustv playground
use std ui;
use std layout as l;
use std forms;

fn main() -> result<unit> {
    let p = ui.panel(forms.create(list<forms.Field>())?, [
        ui.button("open", "Open", l.Rect(16, 4, 88, 32))
    ])?;
    let pane = ui.Pane("rail", "", l.Rect(10, 20, 100, 60), l.Size(240, 48), ["open"]);
    let first = ui.view(p, [pane])?;
    let next = ui.view_scroll(first, 34, 28, true, false, 40);
    let visible = ui.placements(next)[0];
    let event = ui.pointer(10, 24, true, true, false);
    let target = option_ok_or(ui.view_target(next, event), "button")?;
    print(f"{visible.left} {visible.visible.width} {target.x}");
    print(option_unwrap_or(ui.view_hit(next, 10, 24), "miss"));
    let held = ui.view_step_inset(next, event, 9)?;
    print(f"{ui.view_captured(held)}");
    print(int_text(list_len(ui.scrollbars(held))));
    let up = ui.view_step(held, ui.pointer(10, 24, false, false, true))?;
    print(option_unwrap_or(ui.action(ui.view_panel(up)), "cancelled"));
    ok(())
}
```

```text
24 64 24
open
true
1
open
```

### `ui.placements`

Read visible controls in paint order. Clip each to `visible` on screen. Begin the source at `left`, `top` inside the original control. Both offsets stay nonnegative even when the unclipped control would begin offscreen.

### `ui.scrollbars`

Get visible tracks and optional thumbs in screen coordinates. A parent can clip a thumb entirely while leaving part of the track visible. Use `dragging` for feedback.

### `ui.view_hit`

Find the top control under a screen point after clipping. Disabled controls block the hit. Right and bottom edges are exclusive. Scrollbars and empty areas return `none()`.

### `ui.view_target`

Resolve a press or captured pointer sample to the control and zero-based pixel coordinates inside it. While dragging outside the control the result clamps to its nearest pixel. Use these coordinates with `ui.lines` and `ui.line_index` to supply a text caret in the event.

### `ui.view_captured`

Return true while holding a control, thumb or scrollbar track. Continue forwarding release events outside the pane.

### `ui.view_step`

Process a screen-space pointer or keyboard event. A track click pages toward the pointer. Dragging uses the initial grip point. Tab and failed validation reveal the new focus. Pointer presses leave a partly visible control in place. Read `ui.action(ui.view_panel(next))` before the next event.

### `ui.view_step_inset`

Process the same event with each slider's endpoints moved in by the given number of pixels. Leave at least two distinct endpoint pixels. All other control geometry stays unchanged.
