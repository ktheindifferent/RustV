# Arduino and firmware

Compile a RustV program to a raw flash image or Intel HEX for the [supported AVR boards](api/arduino.md#choose-a-board-and-pin). Start with the LED example, then use the light probe to send a serial capture to a broker.

## Build and check a board file

The [blink example](../examples/arduino/blink.rv) toggles the onboard LED every half second. From a source checkout, build the tool and check the board declarations with the ordinary RustV checker.

```sh
make compiler-arduino
build/rustv1 check --fast --lib examples/arduino/blink.rv
build/rustv-arduino uno examples/arduino/blink.rv build/blink.hex
```

In an installed SDK, use the included [command source](../examples/arduino/compile.rv) with `rustv run examples/arduino/compile.rv -- uno examples/arduino/blink.rv blink.hex`. A `.hex` destination receives Intel HEX. A `.bin` destination receives raw flash bytes starting at address zero. The compiler reports the required memory and publishes the output only after successful compilation. No AVR C compiler or assembler is needed.

## Language subset

- Supply `fn setup()` and `fn cycle()`. Both take no parameters and return unit. Define helpers before calling them. A helper takes up to eight scalars or fixed arrays and returns `unit`, `bool`, `u16` or `int`. Recursive calls are unsupported.
- Use `const LED = 13` for an integer pin or `const MAX: u16 = 1023u16` for a runtime value. Board operations require literal or named constants for pins, channels, rates, modes and I²C device addresses. EEPROM byte addresses may also be computed. Pass a quoted literal to `serial_text`.
- Use `let`, `let mut`, assignments and arithmetic compound assignments. Names cannot shadow a local or constant. Use `if`, `else` with a block, `for`, `while`, `loop`, `break`, `continue`, `return` and a final value expression. A value-returning helper must cover all paths.
- Use `+`, `-`, `*`, `/`, `%`, `&`, `|`, `^`, `~`, `<<` and `>>` on `u16`. Arithmetic wraps at sixteen bits. Shift counts are constants from 0 through 15. Division or remainder by zero halts execution. Comparisons are unsigned. Booleans support equality, `!`, `&&` and `||` with short-circuit evaluation.
- Declare a runtime index with `let mut cursor: int = 0;`. On AVR a runtime `int` ranges from 0 through 65,535. It supports arithmetic, `&`, `|`, `^` and comparisons. Overflow and underflow halt execution. Keep larger constant arguments such as baud rates in their board calls.
- The limits are 128 KiB of source, 32,768 tokens, 128 functions, 24 nested blocks and 40 nested expression levels. The browser has smaller [playground limits](playground.md). Imports, dynamic collections, heap allocation, interrupts and general host calls are outside this target.

## Keep samples in a fixed array

Use an array of `u16`, `bool` or bounded `int` values. Supply individual elements, repeat a value with `array[0u16; COUNT]` or use `array<bool, 0>[]` for an explicitly empty array. A length is an integer literal or a named constant defined before use. A repeated initializer runs once, even for zero elements.

```rustv
host fn analog_read(int channel) -> u16;
host fn serial_begin(int baud);
host fn serial_u16(u16 n);

const COUNT = 8;

fn mean(array<u16, COUNT> samples) -> u16 {
    let mut sum = 0u16;
    for value in samples { sum += value; }
    sum / 8u16
}

fn setup() { serial_begin(115200); }

fn cycle() {
    let mut samples = array[0u16; COUNT];
    for i in 0..array_len(samples) { samples[i] = analog_read(0); }
    serial_u16(mean(samples));
}
```

A range evaluates its bounds once and excludes the upper bound. Use `for i, value in samples` to get the index and the original value. A loop reading a mutable array takes a snapshot, so updates during the loop do not change later values. An immutable array needs no snapshot. Use a range to read changes as you go.

A constant index outside the array is a compile error. A bad computed index stops the board before the memory access. For a recoverable read, use `let reading = array_get(samples, cursor);` and `option_unwrap_or(reading, 0u16)`. The fallback expression always runs. The same option operations, including `is_some` and `is_none`, work with `to_int` and `to_u16`.

Parameters and locals use static slots initialized on entry. Each scalar and array element takes two bytes, each optional scalar three. Binding an array to another name and passing it to a helper both copy the array. A range reserves four bytes. An array loop reserves another two bytes for a named value. A mutable array snapshot costs the size of the array, unless the value is discarded with `_`. To keep samples between readings, declare the array outside a `loop` inside an entry function. Check the compiler report for the total including the stack.

## Read temperature and humidity

The [climate example](../examples/arduino/climate.rv) uses the [SHT3x-DIS protocol](https://sensirion.com/media/documents/213E6A3B/63A5A569/Datasheet_SHT3x_DIS.pdf). It starts a high-repeatability measurement at address `0x44`, waits 20 ms, then reads six octets. It checks the CRC-8 of each two-byte word before sending one SLIP frame at 115200 baud. The payload carries the original temperature word, checksum, humidity word and checksum. Both words are big-endian. Use `wire.decoder(wire.Format::Slip, 6, false)` because the sensor supplies its own checksums.

```sh
build/rustv-arduino uno examples/arduino/climate.rv build/climate.bin
```

Holding D2 low at reset replays three valid readings and two damaged packets, then idles. Only three frames should arrive. The first contains `66 66 93 80 00 A2`, corresponding to 25 °C and about 50% relative humidity. With D2 high, use a sensor at the configured address. A missing acknowledgement, failed read or bad checksum drops that measurement. The next sampling cycle tries again.

## Board operations

Declare only the functions you need. For example, `host fn digital_write(int pin, bool high);` and `host fn analog_read(int channel) -> u16;`. Parameter names can differ. Types and arity must match this table.

| Declaration after `host fn` | Behavior |
| --- | --- |
| `pin_output(int pin)` | Select output mode and disconnect PWM for this pin. |
| `pin_input(int pin, bool pullup)` | Select input mode with optional internal pull-up. |
| `digital_write(int pin, bool high)` | Set a digital level and disconnect PWM. Configure the direction first. |
| `digital_read(int pin) -> bool` | Sample the pin's input register. |
| `analog_read(int channel) -> u16` | Read ten bits using AVCC as the reference. |
| `analog_write(int pin, u16 duty)` | Drive fast PWM at a clock divisor of 64. Zero is continuously low and 255 or more is continuously high. |
| `delay_ms(u16 duration)` and `delay_us(u16 duration)` | Busy-wait for approximately the requested duration at 16 MHz. Instruction overhead matters for short delays. |
| `serial_begin(int baud)` | Configure UART0 for eight data bits, no parity and one stop bit. |
| `serial_ready() -> bool` and `serial_get() -> u16` | Check for a byte or block for one. Call `serial_begin` before using UART0. |
| `serial_put(u16 value)`, `serial_u16(u16 value)` and `serial_text(text literal)` | Send the low byte, decimal digits or the literal's UTF-8 bytes. Output can block. Each literal byte costs six bytes of flash. |
| `spi_begin(int hz, int mode)` | Configure MSB-first SPI controller mode 0 through 3 at 125,000 Hz or a power-of-two multiple through 8 MHz. Hardware SS starts high. The application controls chip select. |
| `spi_transfer(u16 value) -> u16` | Exchange the low byte. Returns 65535 on timeout. |
| `i2c_begin(int hz)` | Initialize the two-wire controller at 10, 50, 100 or 400 kHz. Supply Hz. |
| `i2c_start(int address, bool reading) -> bool` | Start or repeat a transaction at an unshifted 7-bit address from 8 through 119. Return whether the device acknowledged. |
| `i2c_write(u16 value) -> bool` | Send the low byte and check the acknowledgement. |
| `i2c_read(bool acknowledge) -> u16` | Request a byte. Pass `false` for the last one. Returns 65535 on failure. |
| `i2c_stop() -> bool` | Request STOP and report completion. I²C operations use bounded polling. |
| `eeprom_read(int address) -> u16` | Read one persistent byte. A computed address is checked before access. |
| `eeprom_update(int address, u16 value)` | Check the byte address, write the low byte only if it differs and wait for completion. An invalid computed address halts the board. |

SPI, I²C, ADC, PWM and UART use the board's hardware pins and registers. Avoid assigning the same pin to conflicting functions. Check the [ATmega328P datasheet](https://ww1.microchip.com/downloads/en/DeviceDoc/Atmel-7810-Automotive-Microcontrollers-ATmega328P_Datasheet.pdf) or [ATmega2560 documentation](https://www.microchip.com/en-us/product/atmega2560) for the selected package. The [register reader](../examples/arduino/register_reader.rv) checks acknowledgement, uses a repeated START and recovers after an absent device.

## Send a probe capture to a broker

The [light probe](../examples/arduino/light_probe.rv) samples A0 and drives D5. D2 is an input with a pull-up. A low D2 at startup selects fifteen known readings, including bytes that require SLIP escaping. The board adds CRC-16 to each reading. Its normal sampling loop sends a reading approximately every 100 ms at 115200 baud.

[QEMU's Uno model](https://www.qemu.org/docs/master/system/target-avr.html) supports serial output and has limited peripheral emulation. Its unused D2 input reads low in this demo. On Linux, create the sample capture and pass it to the [MQTT node](api/mqtt.md) with a test broker listening on loopback port 1883.

```sh
build/rustv-arduino uno examples/arduino/light_probe.rv build/probe.bin
timeout 2s qemu-system-avr -machine uno -bios build/probe.bin \
    -nographic -monitor none -serial stdio > build/probe.slip
build/rustv1 run examples/iot/sensor_node.rv -- 1883 build/probe.slip
```

The firmware continues to run after sending the trace. The timeout stops the emulator and normally returns 124. The node recovers complete, valid frames from the capture, computes medians of 113, 510 and 913 and checks broker delivery at QoS 0, 1 and 2. Use `-` as the second argument for a binary stream on standard input.

## Graph a climate capture

Run `make check-arduino` on Linux with `qemu-system-avr` and GNU timeout to create `build/avr-climate.out`. To use a real board, capture the [climate example](../examples/arduino/climate.rv) as binary serial data at 115200 baud. Stop at a SLIP frame boundary. The [logger](../examples/iot/climate_log.rv) reads up to 65,536 bytes, checks each packet with [`std sensors`](api/sensors.md) and writes a CSV series for one channel. A bad measurement leaves any previous CSV intact.

```sh
build/rustv1 run examples/iot/climate_log.rv -- sht3x temperature build/avr-climate.out build/temperature.csv
build/rustv1 run examples/iot/climate_log.rv -- sht3x humidity build/avr-climate.out build/humidity.csv
build/rustv1 run examples/web/fieldbook.rv
```

Open the printed loopback URL and upload each CSV to [Fieldbook](../examples/web/fieldbook.rv). The first replayed sample is 25 °C and about 50% relative humidity. For a pipe, use `-` in place of either path. Set the family to `sht4x` only for captures from that family. The two payload formats look alike and their humidity conversions differ.
