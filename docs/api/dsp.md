# Filter audio and sensor readings

Use [RustV filter sections](../../core/dsp/dsp.rv) for an equalizer, a live sensor stream or a saved recording. Start with a sample rate in frames per second. Each frame contains one sample per channel, so interleaved stereo reads left, right, left, right. The two channels share coefficients and keep independent histories.

## Smooth a sensor stream

A two-sample average uses the current reading and its predecessor. Prime it with the first reading to start on the signal. Keep the state between packets, even if the packets have different sizes.

```rustv playground
use std dsp;

fn main() -> result<unit> {
    let smooth = dsp.biquad([1f64, 1f64, 0f64], [2f64, 0f64, 0f64])?;
    let sensor = dsp.prime(dsp.cascade([smooth], 1)?, [20f64])?;
    let first = dsp.process(sensor, [20f64, 22f64, 26f64])?;
    let last = dsp.process(first.next, [22f64, 20f64])?;
    let row = dsp.coefficients(dsp.sections(sensor)[0]);
    print(f"{dsp.channels(sensor)} channel, first weight {row[0]:.1}");
    for sample in last.samples { print(f"{sample:.1}"); }
    let fresh = dsp.process(dsp.reset(first.next), [22f64])?;
    print(f"After reset {fresh.samples[0]:.1}");
    ok(())
}
```

```text
1 channel, first weight 0.5
24.0
21.0
After reset 11.0
```

The first answer averages 26 from the first packet and 22 from the second. Resetting starts with a previous reading of zero, so the answer drops to 11.

### `dsp.biquad`

Pass three numerator coefficients `[b0, b1, b2]` and three denominator coefficients `[a0, a1, a2]` in increasing delay order. Divide both polynomials by `a0`. With the resulting coefficients the recurrence is

`y[t] = b0 x[t] + b1 x[t-1] + b2 x[t-2] - a1 y[t-1] - a2 y[t-2]`

Use zeros for unused terms. The leading denominator must be finite and nonzero. Every normalized coefficient must be finite and both poles must lie strictly inside the unit circle. These checks apply to the design functions too. A design that rounds to an unstable section returns an error.

### `dsp.coefficients`

Return `[b0, b1, b2, 1, a1, a2]` for inspection or export as one row in a second-order sections table. Pass the first three and last three values back to `dsp.biquad` to rebuild the section.

### `dsp.cascade`

Combine 1 to 64 sections in signal order. Start with zero history for 1 to 64 channels. A single pole pair needs two `f64` delays per channel. Keep the same channel order when passing new blocks.

### `dsp.channels`

Return the number of samples per frame.

### `dsp.sections`

Return the stages in processing order. Use them with `dsp.response` or `dsp.zero_phase`.

### `dsp.reset`

Return a filter with zero delays, keeping the channel count and coefficients.

### `dsp.prime`

Initialize all delays as if exactly one supplied frame had been repeating indefinitely. Each stage passes its steady output to the next stage. This often reduces the transient when a stream starts with a nonzero offset. Priming requires a finite sample for each channel and a finite result.

### `dsp.process`

Process interleaved `f64` frames in transposed direct form II. The result holds the output and the next state. Passing that state to the next block produces the same samples as processing the joined input. Empty input leaves the state unchanged. Incomplete frames, blocks above 16,777,216 samples, nonfinite samples and nonfinite delays return errors. The input state remains usable after an error.

## Shape a stereo mix

Cut energy below 80 Hz, then pull a narrow band down by 6 dB. The measured gain near the center is about one half. A sample sent only to the left channel leaves the right channel silent.

```rustv playground
use std dsp;

fn main() -> result<unit> {
    let rate = 48000f64;
    let mut chain = dsp.butterworth_high_pass(rate, 80f64, 2)?;
    push(chain, dsp.peaking(rate, 1200f64, 3f64, -6f64)?);
    let center = dsp.response(chain, rate, 1200f64)?;
    let start = dsp.cascade(chain, 2)?;
    let audio = dsp.process_pcm(start, [0.75, 0.0, 0.0, 0.0])?;
    print(f"Gain {center.magnitude:.3}");
    print(f"Right {audio.samples[3]:.2}");
    ok(())
}
```

```text
Gain 0.501
Right 0.00
```

Try replacing `-6f64` with `6f64`. A boost needs headroom. Check `pcm.peak` before converting the result to integer [WAV](wav.md) data.

The following designs take a finite, positive sample rate and a finite frequency strictly between zero and half the rate. Frequencies use hertz. A larger positive quality factor `q` produces a narrower band or more resonance. The equalizer sections follow the [W3C Audio EQ Cookbook](https://www.w3.org/TR/audio-eq-cookbook/).

### `dsp.process_pcm`

Accept and return interleaved `f32` samples for [audio processing](pcm.md). Coefficients, calculations and delays use `f64`. Only the final samples are rounded. Values outside the finite output range return an error. The function leaves peaks above one intact.

### `dsp.response`

Evaluate the complex transfer function of 1 to 64 sections at one frequency. Both zero and half the sample rate are allowed here. Read `magnitude` as linear gain and `phase` as radians. A zero magnitude reports zero phase. Singular denominators or a nonfinite response return an error.

### `dsp.peaking`

Apply a finite gain in decibels at the center. Negative values cut, positive values boost. Use the same `q` and opposite gains to undo a peak in a cascade.

## Compare filter shapes

Measure seven sections at 1 kHz. The first two share a cutoff and quality factor. The band-pass and notch share a center but have opposite effects there. The two shelves meet at half of their gain in decibels.

```rustv playground
use std dsp;

fn main() -> result<unit> {
    let rate = 48000f64;
    let center = 1000f64;
    let shapes = [
        dsp.low_pass(rate, center, 0.707107f64)?,
        dsp.high_pass(rate, center, 0.707107f64)?,
        dsp.band_pass(rate, center, 3f64)?,
        dsp.notch(rate, center, 3f64)?,
        dsp.all_pass(rate, center, 3f64)?,
        dsp.low_shelf(rate, center, 1f64, 6f64)?,
        dsp.high_shelf(rate, center, 1f64, -6f64)?
    ];
    for section in shapes {
        let point = dsp.response([section], rate, center)?;
        print(f"{point.magnitude:.3}");
    }
    ok(())
}
```

```text
0.707
0.707
1.000
0.000
1.000
1.413
0.708
```

### `dsp.low_pass`

Keep low frequencies and attenuate high frequencies. For a second-order Butterworth response use `q` near 0.707107.

### `dsp.high_pass`

Suppress low frequencies, including a constant offset, and pass high frequencies. Use the same `q` convention as `dsp.low_pass`.

### `dsp.band_pass`

Pass a band with unit gain at the center and zeros at both ends of the frequency range.

### `dsp.notch`

Reject a frequency such as mains hum. Increase `q` to affect fewer neighboring frequencies.

### `dsp.all_pass`

Change phase while keeping the magnitude at one. Useful for aligning narrow bands of two signals.

### `dsp.low_shelf`

Apply the given decibel gain at the low end, approaching unity at the high end. Supply a slope above zero and at most one. A slope of one gives the steepest monotone transition.

### `dsp.high_shelf`

Apply the gain at the high end, keeping unity at the low end. The slope has the same range as `dsp.low_shelf`.

## Filter a saved capture

A forward and backward pass can smooth a recording without shifting peaks in time. This method uses future samples. For a live stream, keep the state from `dsp.process` instead.

```rustv playground
use std dsp;

fn main() -> result<unit> {
    let chain = dsp.butterworth_low_pass(100f64, 10f64, 5)?;
    let gain = dsp.response(chain, 100f64, 10f64)?;
    let high = dsp.butterworth_high_pass(100f64, 10f64, 5)?;
    let readings = [12f64; 64];
    let smooth = dsp.zero_phase(chain, 1, readings, 18)?;
    let detail = dsp.zero_phase(high, 1, readings, 18)?;
    print(f"One pass {gain.magnitude:.3}");
    print(f"Two passes {gain.magnitude * gain.magnitude:.3}");
    print(f"High-pass frames {list_len(detail)}");
    print(f"Last reading {smooth[63]:.1}");
    ok(())
}
```

```text
One pass 0.707
Two passes 0.500
High-pass frames 64
Last reading 12.0
```

### `dsp.butterworth_low_pass`

Design a low-pass cascade with order 1 through 32. A single pass has half power at the cutoff. Odd orders put a first-order section first. All remaining sections run from lowest to highest `q`.

### `dsp.butterworth_high_pass`

Design a high-pass cascade using the same order range and cutoff convention. Use `dsp.cascade` to start a stream from either design.

### `dsp.zero_phase`

Supply the sections, channel count, complete nonempty input and a padding length in frames. Extend both ends by odd reflection about each endpoint. Initialize the first pass from the extended first frame and the reverse pass from the last forward output frame. Reverse whole frames to preserve channel order. Remove padding and return the original number of samples.

Zero disables padding. Padding must be shorter than the recording and the extended signal must fit the block limit. The combined gain is the square of the one-pass magnitude. Edge effects can remain near either end. For comparisons with [SciPy streaming filters](https://docs.scipy.org/doc/scipy/reference/generated/scipy.signal.sosfilt.html) export the normalized rows. For [forward and backward filtering](https://docs.scipy.org/doc/scipy/reference/generated/scipy.signal.sosfiltfilt.html) set `padtype="odd"` and use the same `padlen`.
