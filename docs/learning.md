# Train an image classifier

Ink Lab learns four marks on an eight-by-eight grid. Draw a plus, a cross, a box or a diamond and watch the scores change as you draw. The [Lantern pad](../examples/ai/ink_pad.rv) includes a small trained model, so you can try it before running the trainer.

![Ink Lab showing a hand-drawn cross, four sample buttons and class scores](assets/ink.png)

For stroke sequences, [fly a mail route in Windpost](#recognize-a-drawn-gesture). To reconstruct an image, [enlarge a sprite with Loupe](#enlarge-a-sprite-with-loupe).

## Try the pad

With the [Lantern development SDK](lantern.md#build-the-development-sdk), run the two source files together from the checkout root.

```sh
make compiler-lantern
build/lantern-local/rustv1 run examples/ai/ink.rv examples/ai/ink_pad.rv
```

Pick a sample, or press **C** to clear the pad. Drag from an empty cell to draw. Start on a filled cell or use the right mouse button to erase. **Z** undoes a stroke, sample or clear. **Escape** closes the window.

The pad predicts only after the pixels change. On a blank pad it leaves the scores empty. A score is the model’s share of the four possible answers. Other shapes can also receive high scores. For example, break one edge of the box and watch the other scores as you erase.

### Take the pad offline

With the [web target](lantern-web.md), export a single HTML file including the model and a [recorded drawing](../examples/ai/ink_pad.json).

```sh
make compiler-lantern-web
build/lantern-local/rustv1 web --replay examples/ai/ink_pad.json examples/ai/ink.rv examples/ai/ink_pad.rv -o build/ink.html
```

Open `build/ink.html` directly in a browser. Choose **Replays → Watch example** to see a cross take shape. Use **Resume** if the browser prefers reduced motion. Add `--playground` after `web` to include the source.

## Train from scratch

Use the regular compiler for the [trainer](../examples/ai/learn_ink.rv). It generates all samples locally. The optional output path receives the final weights. Use a new name to keep the supplied model.

```sh
make compiler
build/rustv1 build examples/ai/ink.rv examples/ai/learn_ink.rv -o build/learn-ink
build/learn-ink build/trained.safetensors
```

Every batch contains four classes at twelve different centers, with fresh deterministic noise on every pixel. Four other centers stay out of training. After 60 steps the trainer reads back the exported weights and tests each held-out center with four noise patterns per class. On the reference run it recognized all 64 of those marks.

The [shared graph](../examples/ai/ink.rv) has 148 trainable numbers.

| Layer | Output per image | Parameters |
| --- | --- | ---: |
| Eight three-by-three filters, bias and ReLU | 6 × 6 × 8 | 72 + 8 |
| Strongest response and average response of each filter | 16 | 0 |
| Matrix product and bias | 4 scores | 64 + 4 |

Each image is a single channel. Its enclosing [tensor](api/tensor.md) has shape `[batch, 8, 8, 1]`. Pooling the whole response map lets the model recognize a feature at different positions. Averaging it also tells the model how often that feature occurs.

The trainer requests `loss`. The graph compares the four raw scores with a [one-hot label](api/neural.md) using cross entropy. [Reverse-mode differentiation](api/autodiff.md) sends gradients through both pooling branches to the same filters. Each Adam step limits the global gradient norm to one and uses a learning rate of 0.025. The pad requests `probability` instead. That branch needs no labels.

## Save the right state

At step 30 the trainer writes the optimizer state to an in-memory [SafeTensors file](api/safetensors.md), reads it back, checks equality and continues from the restored state. For a restart across processes, persist those bytes and keep the same graph and data generator. The step number also chooses the next batch’s noise.

| Purpose | Saved data | Number format |
| --- | --- | --- |
| Continue training | Weights, both Adam moments and the update count | `F64` |
| Run the pad | Weights and a model version | `F32` |

The pad embeds `examples/ai/ink.safetensors` at compile time. To try your own trained file, change the `embed_bytes` path in a copy of the pad beside that file and rebuild. The loader checks the model tag, all four names, types and dimensions before use.

## Test the model on damaged marks

```sh
build/rustv1 test examples/ai/ink.rv examples/ai/ink_test.rv
```

The [tests](../examples/ai/ink_test.rv) check all 64 clean marks. A second set uses only the held-out centers, removes one lit cell from each mark and increases pixel noise from 12% to 20%. The supplied weights recognized 233 of those 256 damaged marks on the reference run. The test requires at least 224. These synthetic examples measure this generator’s four shapes. For handwriting or a new drawing style, train and evaluate on examples of that style.

## Recognize a drawn gesture

[Windpost](../examples/ai/windpost.rv) uses the order of the points in a stroke. Draw a circle clockwise, then draw over the same path in reverse. The shape stays the same, but your direction tells the pilot which signal you meant.

![A mail plane over the island with the next wind signal on a card](assets/windpost.png)

### Fly the route

From a checkout with the [Lantern SDK](lantern.md#build-the-development-sdk), run the shared model, sample generator and game together.

```sh
make compiler-lantern
build/lantern-local/rustv1 run examples/ai/ribbons.rv examples/ai/ribbon_samples.rv examples/ai/windpost.rv
```

Draw the signal on the card in one continuous stroke over the island. Lift your finger or release the mouse button to submit it. Follow the arrow for swipes and circles. Either direction works for a peak or a valley. Deliver all eight signals to finish.

- Press **Space** to toggle the guide and **Escape** to cancel a stroke.
- Press **P** for practice. Move between signals with **Left** and **Right**. Watch how a reversed swipe changes the answer. Press **P** again to return to the route.
- Press **R** to start over. A score of at least 60% on the requested signal advances the plane if that signal wins. Short strokes and long scribbles can be rejected before scoring. The eight scores compare the available choices. An unfamiliar shape can still score highly.

Export a self-contained page with the [recorded route](../examples/ai/windpost.json) and the trained weights. Open it locally and pick **Replays → Watch example**. Use the compiled [web target](lantern-web.md) for this canvas.

```sh
make compiler-lantern-web
build/lantern-local/rustv1 web --replay examples/ai/windpost.json examples/ai/ribbons.rv examples/ai/ribbon_samples.rv examples/ai/windpost.rv -o build/windpost.html
```

### Train the gesture reader

The regular SDK can [train](../examples/ai/learn_ribbons.rv) and [test](../examples/ai/ribbons_test.rv) the model without opening a window. Choose a new output file to keep the supplied weights. Omit the output path to train and evaluate in memory.

```sh
build/rustv1 test examples/ai/ribbons.rv examples/ai/ribbon_samples.rv examples/ai/ribbons_test.rv
build/rustv1 build -O examples/ai/ribbons.rv examples/ai/ribbon_samples.rv examples/ai/learn_ribbons.rv -o build/learn_ribbons
build/learn_ribbons build/reader.safetensors
```

1. The [generator](../examples/ai/ribbon_samples.rv) varies angle, speed, sampling rate, size, start position and jitter. Each training batch has three examples of each signal.
2. [Preprocessing](../examples/ai/ribbons.rv) fits a [stroke](api/strokes.md) inside a square and resamples it by distance. Each time step carries two coordinates and a unit direction. Training and gameplay call the same function.
3. A [GRU](api/autodiff.md#carry-state-across-a-stream) reads 12–24 steps per row. Lengths mask the padding. A linear layer maps the last valid 12-value state to eight scores. Training minimizes sparse cross-entropy and uses Adam with gradient clipping.
4. After 240 updates the trainer writes 752 parameters as F32 values in a [SafeTensors](api/safetensors.md) buffer. It reloads that buffer to measure accuracy on 512 fresh synthetic strokes. The separate test suite uses manually specified paths and their scaled, translated and reversed copies.

The shipped model recognized all 512 generated test strokes in the reference run. That measures performance on this generator. To evaluate a drawing app, collect new examples across people, devices and input speeds, keep them out of training and measure each class separately.

To try another checkpoint in Windpost, copy the three game sources and `windpost.json` into a new directory. Put the new weights there as `ribbons.safetensors` and rebuild using those copies. The program embeds the model when compiled.

## Enlarge a sprite with Loupe

Loupe predicts a 2× sprite from a small RGBA image. Its 288 learned values fit in a 1,528-byte [SafeTensors](api/safetensors.md) file at `examples/ai/loupe.safetensors`. Use it for artwork with silhouettes and simple edges. Try nearest-neighbor resizing when the exact grid of a pixel drawing matters.

### Enlarge an image or an atlas

Use a new output name. This example reads an existing PNG. Replace `icon.png` with an image of up to 65,536 pixels and at most 512 pixels along either edge.

```sh
build/rustv1 build examples/ai/loupe.rv examples/ai/enlarge.rv -o build/enlarge
build/enlarge icon.png build/icon-2x.png
```

For a sprite sheet from [Cutline](web-forms.md#pack-sprites-in-cutline), pass the complete RVAT file. The model sees one restored sprite at a time, so an adjacent tile in the packed image cannot supply colors to the prediction.

```sh
build/enlarge --atlas sprites.rvat build/sprites-2x.rvat
```

Loupe restores the margins, doubles both dimensions, trims transparent edges, adds a one-pixel gutter and extrudes one pixel. The new atlas preserves frame names and order. Look up the [new rectangles](api/atlas.md) by name. The input limit is 4 MiB, 256 frames and 65,536 pixels across all restored sprites. A thin or repeated frame counts at its full source size. A frame's edges may each contain up to 512 pixels.

### Train on masks

```sh
build/rustv1 build examples/ai/loupe.rv examples/ai/loupe_samples.rv examples/ai/learn_loupe.rv -o build/learn-loupe
build/learn-loupe build/learned.safetensors
build/enlarge icon.png build/trained-2x.png build/learned.safetensors
build/rustv1 test examples/ai/loupe.rv examples/ai/loupe_samples.rv examples/ai/loupe_test.rv
```

1. [Generate shapes](../examples/ai/loupe_samples.rv) on a 16 × 16 grid. Average each 2 × 2 square to make an 8 × 8 input. The trainer visits 3,840 examples in 480 steps. Validation uses a separate set of 24 masks.
2. [Detect edges](../examples/ai/loupe.rv) with twelve 3 × 3 filters, then apply one 3 × 3 filter per feature channel. Add the original features to the second layer. A 1 × 1 projection gives four detail values per input pixel.
3. [Rearrange those channels](api/tensor.md#move-channels-into-pixels) into a square. Subtract the average of its four values and add the low-resolution input to each. Before clipping, average pooling recovers the input up to rounding error.
4. Train with Adam and mean squared error. Reload the saved F32 weights before scoring. The bundled model obtained the following results on 128 held-out masks generated by the same procedure. Lower error is better.

| Method | Mean squared error |
| --- | ---: |
| Nearest neighbor | 0.021636 |
| Bilinear | 0.021144 |
| Loupe | 0.015941 |

These measurements cover the generated masks. Evaluate your own artwork separately. The PNG path applies the model to [premultiplied color and alpha](api/vision.md#preserve-transparent-edges) independently. It processes [overlapping tiles](api/vision.md#process-an-image-in-tiles) with two input pixels of context. The final values stay within the local 3 × 3 range so a constant neighborhood stays constant. Clipping, removing premultiplication and rounding to bytes can change the average.

## Edit a sprite in Loupe Studio

Try the [editor](../examples/ai/loupe_view.rv) with the [Lantern SDK](lantern.md#build-the-development-sdk). It begins with a puffin on a 48 × 36 canvas. The two sides show the same drawing enlarged to 96 × 72. The left repeats each input pixel four times. The right uses the [Loupe network](#enlarge-a-sprite-with-loupe). Drag the divider over the bird's eye to compare the results.

```sh
build/lantern-local/rustv1 run examples/ai/loupe.rv examples/ai/loupe_view.rv
```

- Choose **Pen** or a swatch to draw. **Rub** erases to transparency. Release the pointer to record one undo step. Loupe predicts one tile per frame and reuses tiles outside the edited region. The counter below the palette shows how many remain. Saving waits for the last tile. Use **Z** and **Y** to undo and redo up to 32 steps. **Clear** starts a blank drawing. **Puffin** restores the example.
- Use the wheel to zoom around the pointer or the **−**, **Fit** and **+** buttons to zoom at the center. Select **Pan** to drag a magnified view. Tab switches the arrows between the image and the divider. Shift moves sixteen pixels. Escape cancels an active drag or closes the editor.
- **Pixels**, **Both** and **Loupe** set the divider. **Save PNG** or **S** exports the full prediction with transparency, regardless of zoom and divider position. The desktop writes `loupe-<checksum>.png` in the working directory and replaces any file with that name. In the browser, use the player's Save button to download.

Export the [recorded edit](../examples/ai/loupe_view.json) as a self-contained page. Omit `--replay examples/ai/loupe_view.json` to start in the live editor.

```sh
build/lantern-local/rustv1 web --replay examples/ai/loupe_view.json examples/ai/loupe.rv examples/ai/loupe_view.rv -o build/loupe-studio.html
```

The [canvas and divider controls](api/ui.md#pan-and-zoom-a-canvas) only need integer geometry. [Lantern](api/lantern.md#compare-two-images) samples two visible images once per projection. Moving the divider clips these images without running the model again.
