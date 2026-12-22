# Sample switches, timers and sensors

Use `std devices` for deterministic controller logic. Supply samples as numbers and booleans from a board, a replay or a simulation. Keep the returned state for the next sample. See [the sensor node](../../examples/iot/sensor_node.rv) for a complete example with [serial frames](wire.md) and [MQTT](mqtt.md).

## Stay in phase across a counter wrap

A 32-bit millisecond counter eventually restarts at zero. A late reading can span several periods. This timer preserves the original schedule and reports how many periods elapsed. Call it at least once per half cycle, with less than 2³¹ ticks between successive samples.

```rustv playground
use std devices as d;

fn main() -> result<unit> {
    let start = 0xfffffff0;
    let event = d.poll(d.timer(start,10,true)?,9)?;
    let wait = option_unwrap_or(event.remaining,0);
    print(f"{d.elapsed(start,9)} ticks, {event.count} periods, {wait} left");
    let next = d.poll(d.restart(event.timer,100),110)?;
    print(int_text(next.count));
    ok(())
}
```

```text
25 ticks, 2 periods, 5 left
1
```

### `devices.elapsed`

Subtract the low 32 bits of the previous tick from the low 32 bits of the new tick modulo 2³². This cannot count whole wraps between samples.

### `devices.timer`

Start a periodic timer when the last argument is true, or a one-shot when false. The interval must be from 1 to 2³¹−1 ticks.

### `devices.poll`

Return a `Poll` with the new timer, number of expirations since the last call and time remaining to the next deadline. A one-shot fires at most once and then has no deadline. A backwards or ambiguous half-cycle jump gives an error on an active timer.

### `devices.restart`

Reset the phase of an existing timer at the supplied tick, including a finished one-shot.

## Read switches and knobs

A pull-up button normally reads high and goes low when pressed. Let the input settle for five ticks before emitting an edge. A rotary encoder uses two lines to distinguish directions. Sample often enough to observe each transition.

```rustv playground
use std devices as d;

fn main() -> result<unit> {
    let initial = d.button(0,true,true,5)?;
    let candidate = d.sample(initial,1,false)?;
    let stable = d.sample(candidate.button,6,false)?;
    print(f"down {stable.down}, pressed {stable.pressed}");
    let mut knob = d.encoder(false,false,4)?;
    for (a,b) in [(false,true),(true,true),(true,false),(false,false)] {
        let step = d.rotate(knob,a,b);
        knob = step.encoder;
        if step.turn == d.Turn::Forward { print("one step"); }
    }
    let active = d.hysteresis(true,45,40,50)?;
    print(f"lamp {active}");
    ok(())
}
```

```text
down true, pressed true
one step
lamp true
```

### `devices.button`

Initialize the debouncer from the current tick, electrical high level, active-low flag and required stable duration below 2³¹ ticks. Zero accepts changes immediately.

### `devices.sample`

Supply the next tick and electrical level. The accepted press and release flags last one sample. The duration starts at the accepted press, remains available on release and saturates at 2³²−1. The same half-cycle rule as `poll` applies.

### `devices.encoder`

Initialize the two lines and choose 1, 2 or 4 transitions per output step.

### `devices.rotate`

Count `00 → 01 → 11 → 10 → 00` as a forward cycle. Reversals undo incomplete steps. A simultaneous two-bit change signals a missed observation, discards partial movement and starts from the new phase.

### `devices.hysteresis`

Return true at or above the upper threshold and false at or below the lower one. Preserve the previous state between thresholds. The lower threshold must be smaller than the upper.

## Filter and calibrate a reading

A single spike can shift a mean. Compare it with the median before mapping the reading to a device-specific scale. These functions use integer arithmetic.

```rustv playground
use std devices as d;

fn main() -> result<unit> {
    let mut state = d.window(5)?;
    for n in [498,500,990,499,503] { state = d.observe(state,n)?; }
    let stats = option_ok_or(d.summarize(state),"empty")?;
    let mean = option_unwrap_or(d.average(state),0);
    print(f"mean {mean}, median {stats.median}");
    let curve = d.calibration([(0,0),(400,20),(800,80),(1023,100)])?;
    print(int_text(d.convert(curve,stats.median)));
    let duty = d.scale(25,0,100,0,10000)?;
    print(f"pwm {d.pwm(duty,8)?}");
    print(f"{d.voltage(1023,10,3300000)?} microvolts");
    ok(())
}
```

```text
mean 598, median 500
35
pwm 64
3300000 microvolts
```

### `devices.window`

Create an empty rolling window with room for 1 to 4,096 samples.

### `devices.observe`

Add an unsigned 32-bit reading. Once the window is full, overwrite the oldest sample.

### `devices.average`

Return the rounded mean in constant time or `none()` for an empty window.

### `devices.summarize`

Return sample count, minimum, maximum, mean and median, or `none()` before the first sample. Sorting a snapshot preserves the eviction order. Round halves up.

### `devices.scale`

Clamp a reading to the input interval and map to 32-bit output endpoints. Either pair of endpoints can descend. Input endpoints must differ. Round to the nearest integer with ties toward the second output endpoint.

### `devices.calibration`

Create a piecewise linear calibration curve with 2 to 4,096 pairs of 32-bit readings and output values. Input readings must strictly increase.

### `devices.convert`

Find the surrounding readings with binary search and interpolate. Clamp outside the sampled range.

### `devices.voltage`

Convert a raw ADC code of 1 to 32 bits to microvolts using a positive 32-bit reference. The highest code maps to the reference. Values outside the code range give an error.

### `devices.pwm`

Convert a duty cycle of 0 to 10,000 basis points to a register value of 1 to 32 bits. For example, 2,500 means 25 percent.
