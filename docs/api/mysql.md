# Use MySQL prepared statements

Use `std mysql` with a trusted MySQL or MariaDB service on IPv4 loopback. Parameters are text or null. The server prepares each statement and returns binary rows. Check [authentication and transport limits](../databases.md#choose-a-connection) before choosing this driver.

## Query a local service

Use a question mark for each value. With no arguments, the example prints the template. Pass a [configuration file](../databases.md#configure-a-local-project) to run the query against your database.

```rustv
use std db;
use std dotenv;
use std mysql;

fn main() -> result<unit> {
    let cmd = db.statement("SELECT ? AS label", [some("Oak")])?;
    let some(file) = list_first(args()) else { print(cmd.sql); return ok(()); };
    let config = dotenv.load(file)?;
    let user = option_ok_or(map_get(config, "DB_USER"), "missing user")?;
    let name = option_ok_or(map_get(config, "DB_NAME"), "missing database")?;
    let password = option_ok_or(map_get(config, "DB_PASSWORD"), "missing password")?;
    let port = parse_int(option_unwrap_or(map_get(config, "DB_PORT"), "3306"))?;
    let server = db.local(port, user, name, 30000)?;
    let row = mysql.query(server, password, cmd)?;
    print(option_unwrap_or(db.scalar(row)?, "NULL"));
    ok(())
}
```

```text
SELECT ? AS label
```

### `mysql.query`

Open a connection, prepare and execute one statement, read the result and close the connection. The server's parameter count must agree with the supplied list. The timeout covers login and I/O together.

## Manage sessions and transactions

Use a single connection for session state. Use a transaction for a bounded group of transactional statements. This example constructs a command locally and defines both access patterns for use in an application.

```rustv
use std db;
use std mysql;

fn run(db.Config server, text password, db.Statement cmd) -> result<db.Table> {
    let conn = mysql.connect(server, password)?;
    let result_table = mysql.execute(conn, cmd, 5000);
    mysql.close(conn);
    result_table
}

fn together(db.Config server, text password, db.Statement cmd) -> result<list<db.Table>> {
    let count = db.statement("SELECT COUNT(*) FROM books", [])?;
    mysql.transaction(server, password, [cmd, count])
}

fn main() -> result<unit> {
    let cmd = db.select_by(db.Dialect::MySql, "books", ["title"], "id", "7")?;
    print(cmd.sql);
    ok(())
}
```

```text
SELECT `title` FROM `books` WHERE `id` = ?
```

### `mysql.connect`

Negotiate MySQL protocol 4.1 on loopback. Supported plugins are `caching_sha2_password` with fast authentication and the legacy `mysql_native_password` used by some MariaDB installations. Full password exchange, plugin switches, compression, local file upload and multiple statements are unavailable. A cache miss can require full authentication and fail. This driver has no TLS layer.

### `mysql.execute`

Prepare and bind one command on an idle connection. Close the prepared statement after the result. Serialize access to the connection. A failed exchange closes the socket. Server errors return a numeric code without the diagnostic text.

### `mysql.close`

Release the TCP connection and invalidate its aliases. Save the result of `execute` before propagating errors so the cleanup always runs.

### `mysql.transaction`

Execute 1 to 128 statements between `START TRANSACTION` and `COMMIT` on a fresh session. Return the tables in request order. Choose a transactional storage engine and exclude statements that cause implicit commits. Failure closes the connection. Check the outcome before retrying a lost commit reply.

## Encode a request and decode a row

The two request encoders include the packet header. The decoders expect the payload of a single packet. Here the server has assigned statement ID 7. The synthetic metadata describes an unsigned 32-bit integer.

```rustv
use std bytes;
use std db;
use std mysql;

fn main() -> result<unit> {
    let cmd = db.statement("SELECT ?", [some("42")])?;
    let prepare = mysql.prepare_packet(cmd)?;
    let bind = mysql.execute_packet(7, cmd.values)?;
    if bytes.index(prepare, 4) != 22 || bytes.index(bind, 4) != 23 {
        return err("unexpected command");
    }
    let meta = hex"036465660000000176000c2d000b000000032000000000";
    let field = mysql.column(meta)?;
    if field != mysql.Column("v", 3, true) { return err("unexpected metadata"); }
    let row = mysql.data_row(hex"00002a000000", [field])?;
    print(field.name + " = " + option_unwrap_or(row[0], "NULL"));
    ok(())
}
```

```text
v = 42
```

### `mysql.prepare_packet`

Build a sequence-zero `COM_STMT_PREPARE` packet containing only the SQL. Parameter values remain separate.

### `mysql.execute_packet`

Build a [COM_STMT_EXECUTE packet](https://dev.mysql.com/doc/dev/mysql-server/latest/page_protocol_com_stmt_execute.html) with a 32-bit statement ID, a null bitmap, parameter types and length-prefixed data. Treat this packet as sensitive.

### `mysql.Column`

Construct the label, wire type ID and unsigned flag required by the binary row reader. Use matching server metadata for each real result set.

### `mysql.column`

Decode a protocol 4.1 column definition, choosing the displayed label over the original field name. Reject malformed length fields and truncated or trailing metadata.

### `mysql.data_row`

Decode one binary row according to its column vector. Return integers, finite floating-point values, decimal strings, date and time values, bit fields as hexadecimal, UTF-8 strings and nulls. Use `HEX(column)` in SQL for arbitrary binary data. Invalid UTF-8, unsupported non-null values and extra bytes fail.
