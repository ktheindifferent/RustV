# RustV library sources

Start with the module name. For example, `use std tensor;` leads to [tensor.rv](tensor.rv). Its spatial and quantized operations live in [tensor/](tensor/). A file in a folder can contribute to several modules. The [library recipes](../mk/library.mk) list the inputs in the order they are compiled.

| Area | Entry points and related code |
| --- | --- |
| Games and graphics | [Lantern](lantern.rv) and [engine helpers](lantern/), [SDL](sdl/), [audio](audio.rv) and [playback](audio/), [physics](physics/), [navigation](navigation.rv), [raster images](raster/), [color](color/), [QR codes](qr/) |
| Applications | [UI](ui.rv) and [widget helpers](ui/), [forms](forms.rv), [data grids](datagrid.rv), [layout](layout.rv), [command lines](cli/) |
| Web and networking | [Sockets](net.rv) and [WebSocket helpers](net/), [HTTP](http.rv), [streaming](http_stream.rv), [client, protocol and storage](http/), [web applications](webapp.rv), [URLs](url/) |
| Databases | [SQL builders, PostgreSQL, MySQL and SQL Server](database/) |
| Models and data | [Tensors and differentiation](tensor/), [neural networks](neural.rv), [transformers](transformer.rv), [vision](vision.rv), [statistics](stats/), [random numbers](random/) |
| Operating systems | [UEFI](uefi.rv) and [image builder](uefi/), [freestanding routines](native/), [ELF](elf.rv), [disk layouts](disk.rv), [FAT](fat.rv) |
| Boards and devices | [Arduino](arduino.rv) and [board helpers](arduino/), [sensors](sensors.rv), [wire formats](wire.rv), [Modbus](modbus.rv), [MQTT](mqtt.rv) |
| Text | [Text and decimal conversion](text/), [Unicode](unicode/), [regular expressions](regex/), [syntax](syntax/), [time zones](time/) |
| Files and formats | [Files and directories](fs/), [Git history](git/), [streams](io/), [bytes](bytes/), [compression and archives](compression/), [CSV](csv/), [JSON](json/), [Parquet](parquet/), [TOML](toml/) |
| Shared code | [Test helpers](test/), [processes](process.rv), [runtime helpers](runtime/), [hashes](hash/), [identifiers](ids/) |

Large image codecs have their own folders under [raster/](raster/). Keep embedded tables next to the source that reads them. Source paths are independent of RustV import names.

## Find the rest of a feature

For `tensor`, see [the reference](../docs/api/tensor.md), [the SDK adapter](../stdlib/modules/tensor.rs) and [the contracts](../tests/contracts/stdlib/tensor.rv). For integration tests, use the [test index](../tests/README.md). For build rules and how to expose a new call, see [repository layout](../PROJECT-CONTEXT/structure.md) and [standard library development](../PROJECT-CONTEXT/library.md).
