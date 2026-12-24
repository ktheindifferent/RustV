# Exchange sensor messages with MQTT

Use `std mqtt` to build [MQTT 3.1.1](https://docs.oasis-open.org/mqtt/mqtt/v3.1.1/os/mqtt-v3.1.1-os.html) packets or run an in-memory client. The caller owns the stream, sends outgoing bytes in order and supplies monotonic timestamps. Use a separate decoder for each connection. A [complete sensor node](../../examples/iot/sensor_node.rv) exchanges real packets with a loopback broker using [TCP](net.md).

To run the node, start a test broker on a local port with anonymous access. Run `build/rustv1 run examples/iot/sensor_node.rv -- 1883` from the checkout, replacing `1883` with the port. The node uses only `127.0.0.1`, subscribes to `rustv/demo/probe/light` and publishes three simulated ADC readings. The output shows one reading per delivery level.

To use the [Arduino light probe](../boards.md#send-a-probe-capture-to-a-broker), pass a capture after the port or use `-` for a stream on standard input. The node collects fifteen good SLIP frames from the first 4096 bytes before connecting. It skips oversized frames, damaged checksums and values outside the ten-bit ADC range. A stream with too few valid readings fails before publication.

## Build a publication

A topic names the data. A filter can select several topics. Quality of service 0 sends once without waiting, 1 expects an acknowledgement and allows duplicate delivery, and 2 uses a four-packet exchange to deliver once within a session.

```rustv playground
use std mqtt as m;
use std encoding;

fn main() -> result<unit> {
    let value = m.Message("floor/4/temp",b"23",1,false);
    let packet = m.parse(m.publish(value,7,false)?)?;
    let msg = option_ok_or(packet.message,"missing reading")?;
    if m.topic_matches("floor/+/temp",msg.topic)? {
        print(msg.topic + " = " + encoding.text(msg.payload)?);
    }
    print(encoding.hex(m.receipt(m.Kind::PubAck,packet.id)?));
    ok(())
}
```

```text
floor/4/temp = 23
40020007
```

### `mqtt.Message`

Supply a nonempty topic, a binary payload, a QoS from 0 to 2 and a retain flag. A topic excludes `+` and `#`. A retained publication with empty data clears the broker's retained value for that topic.

### `mqtt.publish`

Encode a message with its packet identifier and duplicate flag. For QoS 0, supply zero and false. For QoS 1 and 2, the identifier must be from 1 to 65,535. The remaining length after the fixed header can be at most 1 MiB.

### `mqtt.parse`

Decode exactly one complete packet. Reject invalid flags, nonminimal lengths, invalid UTF-8 strings, bad identifiers and extra bytes. MQTT strings contain at most 65,535 UTF-8 bytes. This implementation rejects nulls and Unicode noncharacters. Binary fields can contain arbitrary bytes.

### `mqtt.topic_matches`

Match case-sensitive topic levels. `+` consumes one level, including an empty level. A final `#` matches zero or more. A leading wildcard excludes names beginning with `$`. Place wildcards on their own levels.

### `mqtt.receipt`

Encode an acknowledgement carrying only an identifier. Use `PubAck`, `PubRec`, `PubRel`, `PubComp` or `UnsubAck`.

## Read a connection one chunk at a time

A TCP read can contain part of a packet or several complete ones. Here the first read ends inside the CONNECT header.

```rustv playground
use std mqtt as m;
use std bytes as buf;

fn main() -> result<unit> {
    let config = m.Options("node",true,30,none(),none(),none());
    let hello = m.connect(config)?;
    let first = m.feed(m.decoder(1024)?,hello[0..1])?;
    let stream = buf.join([hello[1..],m.ping(),m.disconnect()],b"");
    let batch = m.feed(first.next,stream)?;
    let client = option_ok_or(batch.packets[0].connection,"expected CONNECT")?;
    print(client.client_id);
    print(int_text(list_len(batch.packets)));
    let ack = m.parse(m.connack(false,0)?)?;
    print(int_text(ack.codes[0]));
    if m.parse(m.pong())?.kind == m.Kind::PingResp { print("alive"); }
    m.finish(batch.next)
}
```

```text
node
3
0
alive
```

### `mqtt.Options`

Provide a client identifier, clean session flag, keepalive interval of 0 to 65,535 seconds, optional username, optional binary password and optional last will. Zero disables keepalive. An empty client identifier requires a clean session. Supplying a password requires a username. MQTT packets can contain credentials in clear text. Use a protected transport when required.

### `mqtt.connect`

Encode the protocol name, level 4, flags, keepalive and supplied fields. The will payload and password are length-prefixed binary data of at most 65,535 bytes each.

### `mqtt.connack`

Encode a session-present flag and a result code from 0 to 5. Zero means accepted. A refusal cannot report an existing session.

### `mqtt.decoder`

Set a maximum remaining length up to 1 MiB. The reader checks the bound as length bytes arrive.

### `mqtt.feed`

Feed up to 1 MiB plus five header bytes. Use the returned `next` state for the next read. The batch contains up to 4,096 decoded packets. Use modest reads such as 4 KiB to bound the number of packets. A malformed packet is a protocol error. Discard the decoder and close that connection.

### `mqtt.finish`

Return an error if the stream ends inside a header or payload.

### `mqtt.ping`

Encode PINGREQ.

### `mqtt.pong`

Encode PINGRESP.

### `mqtt.disconnect`

Encode a graceful DISCONNECT before closing a client connection.

## Request topic changes

A single SUBSCRIBE can contain several filters. A SUBACK has one result per filter in the same order.

```rustv playground
use std mqtt as m;

fn main() -> result<unit> {
    let filters = [("lab/+/light",1),("roof/#",2)];
    let subscribe = m.parse(m.subscribe(8,filters)?)?;
    print(int_text(list_len(subscribe.filters)));
    let ack = m.parse(m.suback(subscribe.id,[1,128])?)?;
    print(f"granted {ack.codes[0]}, refused {ack.codes[1]}");
    let remove = m.parse(m.unsubscribe(9,["lab/+/light"])?)?;
    print(int_text(remove.id));
    ok(())
}
```

```text
2
granted 1, refused 128
9
```

### `mqtt.subscribe`

Encode a nonzero identifier and 1 to 4,096 filter and maximum QoS pairs.

### `mqtt.suback`

Encode 1 to 4,096 result codes. A code of 0, 1 or 2 grants that QoS. A code of 128 refuses the corresponding subscription.

### `mqtt.unsubscribe`

Encode an identifier and 1 to 4,096 filters.

## Drive a client session

Retain the returned `client` after every step and write each buffer in `writes` to the stream. Deliver `deliveries` to your application. The next example plays the broker side with a few known packets so it can run without a network.

```rustv playground
use std mqtt as m;

fn main() -> result<unit> {
    let settings = m.Options("probe",false,5,none(),none(),none());
    let hello = m.start(settings,0)?;
    let welcome = m.receive(hello.client,m.parse(m.connack(false,0)?)?,10)?;
    if m.phase(welcome.client) == m.Phase::Online { print("connected"); }
    let watching = m.watch(welcome.client,[("lab/#",1)],20)?;
    let subscribed = m.receive(watching.client,m.parse(m.suback(watching.issued,[1])?)?,30)?;
    let sample = m.Message("lab/humidity",b"55",1,false);
    let sent = m.send(subscribed.client,sample,40)?;
    let (outgoing,incoming) = m.in_flight(sent.client);
    print(f"pending {outgoing} out, {incoming} in");
    let retry = m.reconnect(sent.client,100)?;
    let resumed = m.receive(retry.client,m.parse(m.connack(true,0)?)?,110)?;
    let replay = m.parse(resumed.writes[0])?;
    print(f"replayed {replay.duplicate}");
    let ack = m.parse(m.receipt(m.Kind::PubAck,sent.issued)?)?;
    let done = m.receive(resumed.client,ack,120)?;
    let idle = m.advance(done.client,5110)?;
    let live = m.receive(idle.client,m.parse(m.pong())?,5120)?;
    let remove = m.unwatch(live.client,["lab/#"],5130)?;
    let confirm = m.parse(m.receipt(m.Kind::UnsubAck,remove.issued)?)?;
    let ready = m.receive(remove.client,confirm,5140)?;
    let end = m.stop(ready.client,5150)?;
    if end.writes == [m.disconnect()] { print("finished"); }
    ok(())
}
```

```text
connected
pending 1 out, 0 in
replayed true
finished
```

### `mqtt.start`

Create a connecting client and emit CONNECT. All timestamps use monotonic milliseconds from a common origin, such as `time.monotonic_ms()`. Apply steps to one client in order. Dropping snapshots loses protocol state.

### `mqtt.phase`

Inspect whether the client is connecting, online or closed. Wait for a successful CONNACK before publishing or subscribing.

### `mqtt.receive`

Process a decoded broker packet. Before delivering or storing a PUBLISH, `receive` checks its topic, identifier, QoS, duplicate flag and body size again. This also applies if you edit a packet after decoding. The 1 MiB limit counts the two-byte topic length, UTF-8 topic bytes, any two-byte identifier and the payload.

The client validates acknowledgements against outstanding requests. For incoming QoS 2, it holds a publication until PUBREL, then delivers it once and sends PUBCOMP. Repeated PUBREL sends PUBCOMP again without another delivery. Inspect SUBACK codes on the packet for refused filters. Handle protocol errors by closing the connection.

### `mqtt.watch`

Queue a subscription. The returned `issued` holds its packet identifier. A matching SUBACK sets `completed` on the receive step.

### `mqtt.unwatch`

Queue an unsubscribe request and retain its identifier until UNSUBACK.

### `mqtt.send`

Queue a publication. QoS 0 uses identifier zero. QoS 1 and 2 keep the identifier until PUBACK or PUBCOMP. Bytes in a step must be sent in order. A failed write means the stream may contain a partial packet. Use a new stream to resume.

### `mqtt.in_flight`

Count outstanding outgoing requests and incoming QoS 2 publications separately. Each direction holds up to 256 entries. Pending publications together can hold up to 8 MiB of topic and payload bytes.

### `mqtt.advance`

Check keepalive even when no incoming packet arrives. A quiet interval triggers one ping. Without a ping response in another interval the step returns a timeout error. Set a separate deadline for the initial connection.

### `mqtt.reconnect`

On a new stream, send CONNECT and start a new decoder. Clean sessions drop pending state. Persistent clients resend unacknowledged PUBLISH and PUBREL packets after CONNACK using the original identifiers. An absent broker session clears incoming QoS 2 state. Reissue pending subscription changes. Reestablish desired subscriptions when the broker reports no session. The library keeps state in memory only.

### `mqtt.stop`

Emit DISCONNECT and mark the client closed. Drain the writes, then close the transport.
