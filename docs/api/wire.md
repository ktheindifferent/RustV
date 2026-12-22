# Frame a serial stream

Use `std wire` to send binary messages across a byte stream. Choose [COBS](https://stuartcheshire.org/papers/COBSforSIGCOMM/) for a zero delimiter or [SLIP](https://www.rfc-editor.org/rfc/rfc1055.html) to escape END and ESC. Configure both ends with the same format and checksum setting. The application supplies bytes from a UART, file, radio or socket.

## Inspect the encoded bytes

Stuffing removes the delimiter from the payload. A frame adds the delimiter and optionally a checksum. Unstuffing expects just the encoded content.

```rustv playground
use std wire as w;
use std encoding;

fn main() -> result<unit> {
    let raw = hex"11220033";
    let encoded = w.stuff(w.Format::Cobs,raw)?;
    print(encoding.hex(encoded));
    print(encoding.hex(w.unstuff(w.Format::Cobs,encoded)?));
    print(encoding.hex(w.frame(w.Format::Slip,hex"c0db",false)?));
    let check = w.extend_crc16(w.crc16(b"1234"),b"56789")?;
    print(encoding.hex_int(check));
    ok(())
}
```

```text
0311220233
11220033
c0dbdcdbddc0
29b1
```

### `wire.stuff`

Encode up to 65,535 payload bytes without delimiters or a checksum. A COBS length byte of 255 stands for a complete run of 254 nonzero bytes.

### `wire.unstuff`

Invert `stuff`. A truncated or zero COBS run length, a zero inside a run, an unrecognized SLIP escape or an embedded SLIP delimiter gives an error.

### `wire.frame`

Return the on-wire bytes. COBS ends with zero. SLIP starts and ends with END. When enabled, append the CRC to the payload in big-endian order before stuffing. Empty SLIP packets require a checksum because adjacent delimiters count as padding.

### `wire.crc16`

Compute [CRC-16/IBM-3740](https://reveng.sourceforge.io/crc-catalogue/16.htm#crc.cat.crc-16-ibm-3740) using polynomial `0x1021`, initial value `0xffff`, no reflection and no final XOR. This detects transmission errors. Anyone able to change a message can recompute the checksum.

### `wire.extend_crc16`

Resume the calculation on the next chunk, passing the previous 16-bit result. Use `65535` to start.

## Recover after a damaged packet

Keep `batch.next` across reads. Here the first chunk contains one malformed COBS message and part of the next one. The decoder resumes at the delimiter.

```rustv playground
use std wire as w;
use std encoding;

fn main() -> result<unit> {
    let reader = w.decoder(w.Format::Cobs,64,false)?;
    let first = w.feed(reader,hex"0501000341")?;
    print(f"invalid {first.invalid}, buffered {w.pending(first.next)}");
    let second = w.feed(first.next,hex"4200")?;
    for packet in second.frames { print(encoding.text(packet)?); }
    w.finish(second.next)
}
```

```text
invalid 1, buffered 2
AB
```

### `wire.decoder`

Create a stream decoder for a maximum payload length of 0 to 65,535 bytes. The limit excludes the optional checksum and escaping.

### `wire.feed`

Feed at most 1 MiB at a time. Each batch contains up to 4,096 valid frames. A larger batch gives an error, so retry the previous state with smaller reads. Empty delimiters are ignored. Malformed encodings count as `invalid`. Missing or incorrect checksums count as `corrupt`. A packet above the buffer budget is discarded through the next delimiter, which increments `oversized`. All counts are per batch.

### `wire.pending`

Count buffered encoded bytes. While discarding an oversized packet the count is zero.

### `wire.finish`

At the end of the stream, check for an incomplete packet or an unfinished discard. See [the sensor node](../../examples/iot/sensor_node.rv) for a two-read serial example connected to MQTT.
