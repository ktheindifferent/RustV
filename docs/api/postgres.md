# Query PostgreSQL

Use `std postgres` with a trusted PostgreSQL service bound to IPv4 loopback. The driver uses the [extended query protocol](https://www.postgresql.org/docs/current/protocol-flow.html) and UTF-8 text. It has no TLS layer. Read the [connection limits](../databases.md#choose-a-connection) before deploying.

## Read one value

With no arguments, print the SQL without making a connection. Pass a [settings file](../databases.md#configure-a-local-project) to read a constant back from a running server. The server resolves parameter types, so use a cast when a parameter has no other type context.

```rustv
use std db;
use std dotenv;
use std postgres;

fn main() -> result<unit> {
    let cmd = db.statement("SELECT $1::text AS title", [some("Blue")])?;
    let some(file) = list_first(args()) else { print(cmd.sql); return ok(()); };
    let config = dotenv.load(file)?;
    let user = option_ok_or(map_get(config, "DB_USER"), "missing user")?;
    let name = option_ok_or(map_get(config, "DB_NAME"), "missing database")?;
    let password = option_ok_or(map_get(config, "DB_PASSWORD"), "missing password")?;
    let port = parse_int(option_unwrap_or(map_get(config, "DB_PORT"), "5432"))?;
    let server = db.local(port, user, name, 30000)?;
    let row = postgres.query(server, password, cmd)?;
    print(option_unwrap_or(db.scalar(row)?, "NULL"));
    ok(())
}
```

```text
SELECT $1::text AS title
```

### `postgres.query`

Connect, run a single parameterized statement and close the connection, including on error. One timeout covers startup and I/O. Queries return column labels and nullable text. The final number in a command tag supplies the count where available.

## Reuse a session or group statements

The two functions illustrate different lifetimes. A session allows separate requests and a fresh transaction commits a complete group. The example prints the command without connecting.

```rustv
use std db;
use std postgres;

fn one_session(db.Config server, text password, db.Statement cmd) -> result<db.Table> {
    let conn = postgres.connect(server, password)?;
    let answer = postgres.execute(conn, cmd, 5000);
    postgres.close(conn);
    answer
}

fn both(db.Config server, text password, db.Statement cmd) -> result<list<db.Table>> {
    let clock = db.statement("SELECT CURRENT_DATE", [])?;
    postgres.transaction(server, password, [clock, cmd])
}

fn main() -> result<unit> {
    let cmd = db.select_by(db.Dialect::Postgres, "books", ["title"], "id", "7")?;
    print(cmd.sql);
    ok(())
}
```

```text
SELECT "title" FROM "books" WHERE "id" = $1
```

### `postgres.connect`

Open protocol 3.0 on loopback. A nonempty password requires [SCRAM-SHA-256](https://www.postgresql.org/docs/current/sasl-authentication.html) with a verified server signature. The implementation accepts printable ASCII passwords, 8 to 128 salt bytes and 4096 to 65536 iterations. An empty password opts into a server configured to allow passwordless access. Cleartext and MD5 password requests fail.

### `postgres.execute`

Send a statement on an idle connection, with a timeout in milliseconds for this exchange. Serialize access to the connection. A failed protocol exchange closes the shared socket. A server error exposes the SQLSTATE when available.

### `postgres.close`

Close the underlying TCP connection, including its aliases. Save the result before calling `close` so an early `?` cannot skip cleanup.

### `postgres.transaction`

Run 1 to 128 statements between `BEGIN` and `COMMIT` on one fresh session. The returned tables follow the input order. A failing statement stops the group and closes the connection. Omit transaction control from the inputs. Losing the final reply leaves the commit outcome uncertain.

## Inspect protocol messages

The request encoder emits complete frontend messages. The two decoders take just the payload of one backend message, without its type or length.

```rustv
use std db;
use std bytes;
use std postgres;

fn main() -> result<unit> {
    let cmd = db.statement("SELECT $1::text AS v", [some("7")])?;
    let packet = postgres.request(cmd)?;
    if !bytes.starts_with(packet, b"P") { return err("expected Parse"); }
    let names = postgres.columns(hex"0001760000000000000000000019ffffffffffff0000")?;
    let row = postgres.data_row(hex"00010000000137", list_len(names))?;
    print(names[0] + " = " + option_unwrap_or(row[0], "NULL"));
    ok(())
}
```

```text
v = 7
```

### `postgres.request`

Encode Parse, Bind, Describe, Execute and Sync for an unnamed statement and portal. Values use the text format. The bytes can contain sensitive parameter data.

### `postgres.columns`

Read the labels from a RowDescription body. Reject binary formats, malformed metadata, more than 1024 fields or trailing bytes.

### `postgres.data_row`

Decode an exact-width DataRow body. Negative-one lengths represent null, zero means empty text and other lengths must fit in the payload. Require valid UTF-8 and no trailing bytes.
