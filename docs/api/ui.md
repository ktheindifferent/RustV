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
