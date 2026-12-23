# Read temperature, humidity and pressure sensors

Use `std sensors` to plan an I²C measurement or decode a captured reply. Your program supplies the bytes. The same decoding code works on a workstation, a gateway and in the playground. The [climate logger](../../examples/iot/climate_log.rv) converts serial frames to CSV for [Fieldbook](../../examples/web/fieldbook.rv).

## Check both words of a humidity sample

The two families use the same six-byte response layout. The humidity conversions differ. Choose the decoder that matches the device before processing a capture.

```rustv playground
use std sensors as s;

fn main() -> result<unit> {
    let plan = s.sht3x_request(s.Precision::High);
    print(f"Wait {plan.wait_us} us and read {plan.size} bytes");
    let sample = s.sht3x(hex"6666938000a2")?;
    print(f"{sample.celsius:.2} °C and {sample.humidity:.2}% RH");
    let newer = s.sht4x_request(s.Precision::Low);
    let newer_sample = s.sht4x(hex"6666938000a2")?;
    print(f"SHT4x after {newer.wait_us} us, {newer_sample.humidity:.2}% RH");
    let id = s.sht4x_serial(hex"000081ffffac")?;
    let crc = s.sensirion_crc(hex"beef");
    print(f"Serial {id}, check byte {crc:02x}");
    let damaged = hex"6666938000a3";
    if is_err(s.sht3x(damaged)) { print("Check the humidity bytes"); }
    ok(())
}
```

```text
Wait 16000 us and read 6 bytes
25.00 °C and 50.00% RH
SHT4x after 2000 us, 56.50% RH
Serial 65535, check byte 92
Check the humidity bytes
```

### `sensors.sht3x_request`

Get a single-shot [SHT3x-DIS](https://sensirion.com/media/documents/213E6A3B/63A5A569/Datasheet_SHT3x_DIS.pdf) measurement plan without clock stretching. Select `Precision::Low`, `Medium` or `High`. Send each entry in `writes` as a separate transaction. After `wait_us` microseconds, read `size` bytes directly. The empty `select` field means there is no register pointer to send before reading. The bus address is separate from the plan.

### `sensors.sht4x_request`

Request a [SHT4x](https://sensirion.com/media/documents/33FD6951/662A593A/HT_DS_Datasheet_SHT4x.pdf) measurement with the heater off. The wait includes the conversion time rounded up to a whole millisecond. Read the six bytes together.

### `sensors.sensirion_crc`

Calculate the 8-bit checksum with initial value `0xff` and polynomial `0x31`, most significant bit first. For example, `hex"beef"` gives `0x92`. Each measurement word has its own checksum.

### `sensors.sht3x`

Read a big-endian temperature word and humidity word, each followed by its CRC. The result gives `celsius` and `humidity` in percent. A bad length or either checksum causes an error.

### `sensors.sht4x`

Read the same layout using the SHT4x conversion. Clamp relative humidity to 0 through 100 percent after calibration.

### `sensors.sht4x_serial`

Decode the two checked words returned by SHT4x command `0x89` as a single 32-bit serial number, high word first.

## Read a 1-Wire thermometer

Capture the nine-byte scratchpad after a conversion has completed. The [DS18B20](https://www.analog.com/media/en/technical-documentation/data-sheets/ds18b20.pdf) powers up with 85 °C in its temperature register. A valid checksum alone cannot tell whether a conversion has taken place.

```rustv playground
use std sensors as s;

fn main() -> result<unit> {
    let rom = hex"2801000000000029";
    let id = s.ds18b20_serial(rom)?;
    let remainder = s.one_wire_crc(rom);
    print(f"Device {id}, CRC remainder {remainder}");
    let probe = s.ds18b20(hex"91014b467fff0c1070")?;
    let delay = s.ds18b20_wait(probe.bits)?;
    print(f"{probe.celsius:.4} °C at {probe.bits} bits");
    print(f"Allow {delay} us for the next conversion");
    ok(())
}
```

```text
Device 1, CRC remainder 0
25.0625 °C at 12 bits
Allow 750000 us for the next conversion
```

### `sensors.one_wire_crc`

Compute Dallas 1-Wire CRC-8, least significant bit first, starting at zero. Including a valid trailing check byte gives zero.

### `sensors.ds18b20_serial`

Pass an eight-byte ROM in wire order. Check family `0x28` and the ROM CRC before returning the 48-bit serial number. Keep the original ROM for addressing the device.

### `sensors.ds18b20_wait`

Return the maximum conversion time in microseconds for a resolution of 9 to 12 bits. Other resolutions return an error.

### `sensors.ds18b20`

Check the scratchpad CRC, configuration and temperature range. Decode the signed temperature, clear unused low bits at reduced resolution and return the two signed alarm settings as `low` and `high` in degrees Celsius.

## Start a forced measurement

Start with an idle device. Send the writes in order and wait for conversion. The nonempty `select` field holds the first register address. Write that address and use a repeated START to read the entire result in one burst. Readiness and transport errors belong to your bus driver.

```rustv playground
use std sensors;

fn main() -> result<unit> {
    let barometer = sensors.bmp280_request(1, 4)?;
    print(f"BMP280 needs {barometer.wait_us} us");
    let plan = sensors.bme280_request(1, 4, 1)?;
    print(f"{list_len(plan.writes)} writes");
    print(f"Wait {plan.wait_us} us then read {plan.size} bytes");
    ok(())
}
```

```text
BMP280 needs 13325 us
2 writes
Wait 16200 us then read 8 bytes
```

### `sensors.bmp280_request`

Plan a forced temperature and pressure measurement. Each factor can be 1, 2, 4, 8 or 16. Use 0 for pressure to skip that channel. Temperature is required for compensation. Read six bytes from register `0xf7`.

### `sensors.bme280_request`

Add a third factor for humidity. As with pressure, 0 skips it. Register `0xf2` goes first so the write to `0xf4` latches the new humidity setting. Read eight bytes from `0xf7`.

## Apply factory calibration

Keep one `Calibration` per physical sensor. Read the trim registers after initialization. This example uses the reference coefficients and ADC counts from the [BMP280 datasheet](https://www.bosch-sensortec.com/media/boschsensortec/downloads/datasheets/bst-bmp280-ds001.pdf).

```rustv playground
use std sensors as s;

fn main() -> result<unit> {
    let calibration = s.bmp280_calibration(hex"706b436718fc7d8e43d6d00b270b8c00f9ff8c3cf8c67017")?;
    let reading = s.compensate(calibration, hex"655ac07eed00")?;
    let pa = option_ok_or(reading.pascals, "pressure skipped")?;
    print(f"{reading.celsius:.2} °C");
    print(f"{pa:.1} Pa");

    let bank = hex"706b436718fc7d8e43d6d00b270b8c00f9ff8c3cf8c67017004b";
    let weather = s.bme280_calibration(bank, hex"6a01001425031e")?;
    let sample = s.compensate(weather, hex"655ac07eed007530")?;
    let humidity = option_ok_or(sample.humidity, "humidity skipped")?;
    print(f"{humidity:.2}% RH");
    ok(())
}
```

```text
25.08 °C
100653.3 Pa
50.73% RH
```

### `sensors.bmp280_calibration`

Decode the 24 little-endian coefficient bytes starting at `0x88`. An erased bank or zero pressure divisor returns an error.

### `sensors.bme280_calibration`

Supply the [BME280](https://www.bosch-sensortec.com/media/boschsensortec/downloads/datasheets/bst-bme280-ds002.pdf) banks in register order. Read 26 bytes from `0x88` and seven bytes from `0xe1`. The decoder separates and sign-extends the two 12-bit humidity corrections that share a register.

### `sensors.compensate`

Match the burst length to the calibration. The result includes `celsius` and optional `pascals` and `humidity`. Skipped channels return `none`, as does humidity on a BMP280. Absent temperature, an empty or erased burst, or an invalid pressure scale returns an error. The decoder applies the sensor equations to the supplied bytes. Verify the device ID, operating range and freshness in the application.
