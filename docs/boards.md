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

- Supply `fn setup()` and `fn cycle()`. Both take no parameters and return unit. Define nonrecursive helper functions before calling them. Helpers take up to eight `u16` or `bool` values and return `unit`, `bool` or `u16`. Parameters and locals use static slots that are initialized on entry. To keep state between samples, use a loop with mutable locals inside an entry function.
- Use `const LED = 13` for an integer pin or `const MAX: u16 = 1023u16` for a runtime value. Pin numbers, channel numbers, baud rates, shift counts and other `int` arguments must be literals or named integer constants. Strings passed to `serial_text` must be quoted literals.
- Use `let`, `let mut`, assignments and arithmetic compound assignments. Each local occupies two bytes. Names cannot shadow an existing local or constant. Use `if`, `else` with a block, `while`, `loop`, `break`, `continue`, `return` and a final value expression. A value-returning helper must cover all paths.
- Use `+`, `-`, `*`, `/`, `%`, `&`, `|`, `^`, `~`, `<<` and `>>` on `u16`. Arithmetic wraps at sixteen bits. Shifts accept 0 through 15. Guard division and remainder against zero, which halts the program in a loop. Comparisons are unsigned. Booleans support equality, `!`, `&&` and `||` with short-circuit evaluation.
- The limits are 128 KiB of source, 32,768 tokens, 128 functions, 24 nested blocks and 40 nested expression levels. The browser has smaller [playground limits](playground.md). Use the desktop compiler for larger projects. Imports, collections, allocation, interrupts and general host calls are outside this target.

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
| `eeprom_read(int address) -> u16` | Read one persistent byte. |
| `eeprom_update(int address, u16 value)` | Write the low byte only if it differs, then wait for the write to complete. |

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
