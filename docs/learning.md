# Train an image classifier

Ink Lab learns four marks on an eight-by-eight grid. Draw a plus, a cross, a box or a diamond and watch the scores change as you draw. The [Lantern pad](../examples/ai/ink_pad.rv) includes a small trained model, so you can try it before running the trainer.

![Ink Lab showing a hand-drawn cross, four sample buttons and class scores](assets/ink.png)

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
