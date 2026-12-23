# Upload files with multipart forms

Use `std multipart` to read and write the [multipart form format](https://www.rfc-editor.org/rfc/rfc7578.html#section-4). Keep a filename as display text. Choose storage names yourself, limit the incoming bytes and validate the actual contents before using any upload. The parser never opens files.

## Round trip a form

Each entry retains its field name and optional filename. Two parts with the same field name stay in order. Look up the text and binary entries separately.

```rustv playground
use std multipart as mp;
use std bytes;

fn main() -> result<unit> {
    let photo = mp.file("photos","coast.bin","application/octet-stream",hex"00ff80");
    let credit = mp.Part("credit",none(),"text/plain",b"Jae");
    let message = mp.encode("album-12",[
        credit,mp.field("tag","shore"),mp.field("tag","walk"),photo
    ])?;
    let copy = mp.Message(message.content_type,message.body);
    print(mp.boundary(copy.content_type)?);
    let parts = mp.parse(copy.content_type,copy.body,8,1024)?;
    print(option_unwrap_or(mp.value(parts,"credit")?,"unknown"));
    print(text_join(mp.values(parts,"tag")?," / "));
    let files = mp.files(parts,"photos");
    print(int_text(bytes.len(files[0].data)));
    ok(())
}
```

```text
album-12
Jae
shore / walk
3
```

### `multipart.Part`

Construct an entry from a name, optional filename, media type and bytes. Use `""` for an omitted media type. Even `some("")` marks a file. The encoder checks the metadata before writing any headers.

### `multipart.Message`

Pair a Content-Type string with its body bytes. Construction alone does no validation.

### `multipart.field`

Make a UTF-8 text field without a filename or an explicit Content-Type.

### `multipart.file`

Make a file field. Pass a display name, media type and the original bytes. Use repeated file parts to send multiple selections for one field.

### `multipart.encode`

Encode up to 256 parts into a message of at most 64 MiB. Choose a different boundary if a part contains the delimiter prefix at the start of a line. Names and filenames can contain at most 4,096 UTF-8 bytes each. The encoder quotes backslashes and double quotes and rejects control characters.

### `multipart.boundary`

Extract the required, case-sensitive boundary from a `multipart/form-data` Content-Type. Quoted parameters are accepted. The [boundary syntax](https://www.rfc-editor.org/rfc/rfc2046.html#section-5.1.1) allows 1 to 70 ASCII bytes with no trailing space. Repeated or extended boundary parameters fail.

### `multipart.parse`

Read a complete body using a part count limit and a byte limit for each part. The total body limit is 64 MiB. Each part needs one form-data disposition with a plain `name`. Headers use CRLF, with up to 32 fields in 16 KiB. Nested multipart bodies, extended names, transfer encodings and content encodings are unsupported. The parser preserves filenames literally after quoted-string unescaping. It does no path or percent decoding.

### `multipart.files`

Return matching files in form order. Inspect `data` for the original bytes. A client's declared content type is only a hint.

### `multipart.value`

Read a single matching text field. Return `none()` when absent and an error for a duplicate. Files are skipped. Text input must be UTF-8 with either no declared charset or `utf-8`.

### `multipart.values`

Read all matching text fields in order with the same UTF-8 checks.

## Bind text controls

Reuse the validators from [forms](forms.md) for the non-file fields. Handle binary uploads separately.

```rustv playground
use std multipart as mp;
use std forms;

fn main() -> result<unit> {
    let model = forms.create([forms.required(forms.input("title","Title","",24))])?;
    let data = mp.bind(model,[
        mp.field("title","Coast"),
        mp.file("photo","view.bin","application/octet-stream",hex"ff")
    ])?;
    if forms.valid(data) { print(forms.value(data,"title")?); }
    ok(())
}
```

```text
Coast
```

### `multipart.bind`

Pass the text entries to `forms.bind` and reject files under names reserved for model fields. Check `forms.valid` for validation errors. The application decides which other file names and counts to allow.

## Process a body in chunks

Carry `next` into the next read. A boundary may be split across any two chunks. A part can produce multiple pieces. Use its index and byte offset to append data in order.

```rustv playground
use std multipart as mp;
use std bytes;

fn main() -> result<unit> {
    let msg = mp.encode("small",[mp.field("name","River")])?;
    let state = mp.decoder(msg.content_type,1024,3,128)?;
    let batch = mp.feed(state,msg.body[0..4],false)?;
    let end = mp.feed(batch.next,msg.body[4..bytes.len(msg.body)],true)?;
    for piece in end.pieces {
        let size = bytes.len(piece.part.data);
        print(f"{piece.index} {piece.offset} {size}");
        if piece.last { print("complete"); }
    }
    ok(())
}
```

```text
0 0 5
complete
```

### `multipart.decoder`

Start a parser for the supplied Content-Type. Set a total wire limit of 1 byte to 64 MiB, a part count of 1 to 256 and a per-part payload limit of 0 to 64 MiB. Preamble, epilogue and framing count toward the wire limit.

### `multipart.feed`

Feed bytes with `false` for more input or `true` for the final read. An empty final chunk works. A final piece can have zero bytes when the delimiter arrives later. The final read requires a closing delimiter and ends the decoder. Only commit any saved data after that read succeeds.
