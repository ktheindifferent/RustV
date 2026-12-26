# arduino

Compile RustV for Arduino boards. Import with `use std arduino;`.

[API guide](../../docs/api/arduino.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Choose a board and pin | `arduino.profile`, `arduino.pin`, `arduino.serial` |
| Generate program bytes | `arduino.compile` |

## Source files

[`arduino.rv`](arduino.rv) [`arduino_avr.rv`](arduino_avr.rv) [`arduino_blocks.rv`](arduino_blocks.rv) [`arduino_control.rv`](arduino_control.rv) [`arduino_records.rv`](arduino_records.rv) [View all sources](.)

The [SDK adapter](../../stdlib/modules/arduino.rs) links the implementation to the native runtime.

## Tests

[`stdlib.arduino`](../../tests/contracts/stdlib/arduino.rv) · [`stdlib.arduino_math`](../../tests/contracts/stdlib/arduino_math.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.arduino stdlib.arduino_math --stage 2
```
