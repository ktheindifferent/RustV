# Pack a sprite atlas

`std atlas` works with straight RGBA bytes, four per pixel, in rows from the top left. Use it with a decoded [image](raster.md) or with a sprite drawn in memory. A single sheet and a table of named frames can replace many texture loads in a [Lantern game](../lantern.md#draw-a-trimmed-frame).

## Cut a source image

The two lit pixels in this strip touch at a corner. Four neighbors give two sprites. Allow diagonals to join them. In either case the grid makes two equal cells and keeps each origin.

```rustv playground
use std atlas as a;

fn main() -> result<unit> {
    let icon = a.Sprite("spark",4,2,hex"00000000ffab00ff0000000000000000000000000000000013b4eeff00000000");
    let cells = a.grid(icon,2,1,0,0)?;
    let corner = a.cut(icon,a.Region(0,0,2,2),"left")?;
    let some(dot) = a.trim(corner,1)? else { return err("empty"); };
    if dot.source != a.Region(1,0,1,1) { return err("bad trim"); }
    let islands = a.split(icon,1,1,false)?;
    let joined = a.split(icon,1,1,true)?;
    print(f"{cells[1].sprite.name} starts at {cells[1].source.x}");
    print(f"{list_len(islands)} islands, {list_len(joined)} with diagonals");
    ok(())
}
```

```text
spark-1 starts at 2
2 islands, 1 with diagonals
```

### `atlas.Sprite`

Name an image and supply its dimensions and straight RGBA bytes. The name travels with the sprite through packing and extraction. Treat it as a label, never as a file path.

### `atlas.Region`

Describe an integer pixel rectangle by its top left corner and its width and height. A one-pixel rectangle at the origin is `Region(0,0,1,1)`.

### `atlas.cut`

Copy a nonempty rectangle with a new name. The right and bottom edges are exclusive. The whole rectangle must lie inside the source.

### `atlas.grid`

Give the column count, row count, outer inset and gap between cells. Both dimensions must divide exactly after margins and gaps. Cuts are in row order and keep transparent cells. Grid and split append `-0`, `-1` and so on to the source name.

### `atlas.split`

Keep pixels whose alpha meets the threshold, from 1 through 255. Supply the minimum connected pixel count and whether to include diagonal neighbors. Order follows the first qualifying pixel of each surviving component in row order. Each cut contains only its own pixels, including when one island surrounds another. See [segment labels](vision.md#restore-a-mask).

### `atlas.trim`

Return the smallest cut around all pixels that meet the alpha threshold. Pixels inside that rectangle are unchanged. An empty selection gives `none()`. A threshold of zero retains the entire image, including RGB under transparent pixels.

## Pack and draw

The original sprite is four pixels wide. The sheet only needs two pixels of artwork. One edge copy and one transparent pixel on each side bring the sheet to six by five.

```rustv playground
use std atlas as a;

fn main() -> result<unit> {
    let glow = a.Sprite("glow",4,3,hex"0000000000000000000000000000000000000000102030ff405060800000000000000000000000000000000000000000");
    let options = a.Options(8,8,1,1,1,false);
    let sheet = a.pack([glow],options)?;
    let (w,h) = a.size(sheet);
    let balanced = a.balanced([glow],options)?;
    if a.pixels(sheet) != a.pixels(balanced) { return err("expected one layout"); }
    let some(frame) = a.find(sheet,"glow") else { return err("missing frame"); };
    if a.frames(sheet) != [frame] || a.extract(sheet,"glow")? != glow { return err("wrong frame"); }
    let some(dst) = a.destination(frame,12,6)? else { return err("too small"); };
    print(f"{w} by {h}, draw at {dst.x},{dst.y} with size {dst.width} by {dst.height}");
    if a.hit(sheet,"glow",2,1,128)? && a.pick(sheet,"glow",12,6,6,3,128)? { print("hit"); }
    ok(())
}
```

```text
6 by 5, draw at 3,2 with size 6 by 2
hit
```

### `atlas.Options`

Configure a layout with `Options(width,height,padding,extrude,cutoff,power_of_two)`. For exact pixel round trips choose a cutoff of zero. For a one-pixel edge copy with no additional gap set `extrude` to one and `padding` to zero.

### `atlas.pack`

Choose maximum width and height, transparent padding, edge extrusion, trim threshold and whether to round both output dimensions up to powers of two. Edge copies include corners. Padding goes outside them. Neither appears in a frame's source rectangle. A blank trimmed frame occupies one clear pixel so animation indices stay stable.

Packing tries a skyline layout in descending height and width order, without rotation. It tries power-of-two widths. Without the power-of-two restriction it also tries repeated doublings of the widest padded frame and the maximum width. It keeps the smallest successful area, preferring a shorter perimeter on ties. This heuristic can miss a possible fit. Raise the limits or reduce margins on failure. Padding and extrusion each top out at 8,192 pixels per side.

### `atlas.balanced`

Pack the same sprites with the same settings but prioritize the shortest possible long edge among the candidate layouts. Break ties by area, then perimeter. This is useful when a thin strip would waste space on a square texture or make previews hard to read.

### `atlas.size`

Read the actual width and height of the sheet in pixels.

### `atlas.pixels`

Read the sheet's tightly packed RGBA bytes. Keep its dimensions alongside the bytes when creating a texture.

### `atlas.frames`

List frame metadata in the original input order, regardless of placement.

### `atlas.find`

Look up a frame by its exact name. A missing name gives `none()`.

### `atlas.destination`

Pass a frame and the intended display size of the **original** sprite. Add the returned offset to your draw position and use the returned size for the cropped destination. Coordinates round to the nearest edge, with ties upward. A collapsed rectangle gives `none()`. Each requested dimension must fit a positive signed 32-bit coordinate or be zero.

### `atlas.hit`

Test an integer pixel in the original sprite at an alpha threshold of 1 through 255. Points outside its visible rectangle miss. An unknown name is an error.

### `atlas.pick`

Pass the sheet, name, display width, display height, local pointer x and y, and alpha threshold. The coordinates start at the top left of the original display box. Match `destination` and then choose a source texel at the center of the display pixel. Empty or out-of-bounds pixels miss. Use this with nearest-neighbor drawing.

### `atlas.extract`

Copy a named sprite back into its original dimensions. Removed borders are transparent black. Use threshold zero when packing if their original bytes must survive.

## Save and load a sheet

Store everything in one file, or ship a directory alongside a PNG. Decode the PNG to RGBA before calling `open`.

```rustv playground
use std atlas as a;
use std encoding;

fn main() -> result<unit> {
    let r = a.Region(1,0,1,1);
    let star = a.Frame("star",r,0,0,1,1);
    let sheet = a.sheet(2,1,hex"00000000ffc44bff",[star])?;
    let file = a.encode(sheet)?;
    let index = a.directory(sheet)?;
    let from_file = a.decode(file)?;
    let from_png = a.open(index,a.pixels(sheet))?;
    if from_file == from_png {
        let icon = a.extract(from_file,"star")?;
        print(encoding.hex(icon.rgba));
    }
    ok(())
}
```

```text
ffc44bff
```

### `atlas.Frame`

Describe one entry with its name, sheet rectangle, left and top trim offsets and original width and height. For an uncropped entry use offsets of zero and the rectangle's size.

### `atlas.sheet`

Validate an existing sheet and frame table. Multiple frames may share texels. Dimensions range from 1 to 16,384. The sheet and the sum of the untrimmed frame areas each have a separate limit of 16,777,216 pixels. Supply 1 through 4,096 frames with unique names of 1 through 128 UTF-8 bytes. The same limits apply to packed sheets.

### `atlas.directory`

RVAT version 1 starts with bytes `52 56 41 54 01 00` in hex. Width, height and frame count follow as unsigned 16-bit little-endian values. Each entry stores the name length in one byte, then eight unsigned 16-bit little-endian fields, then the UTF-8 name without a terminator. The fields are sheet x, y, cropped width, cropped height, left trim, top trim, original width and original height.

### `atlas.open`

Read an exact directory with separate RGBA bytes. Checks include name encoding, uniqueness, coordinate bounds, trim offsets and data lengths. A directory does not identify the artwork. Pair it with the matching sheet.

### `atlas.encode`

Append the RGBA bytes to the directory to make a self-contained `.rvat` file.

### `atlas.decode`

Read a self-contained file and validate its directory and pixels. Truncated data and extra bytes are errors.
