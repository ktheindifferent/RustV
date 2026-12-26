# Build SQL and read results

Use `std db` to build statements and handle nullable text. Choose a [database driver](../databases.md) to run the statement. These examples work offline.

## Configure a loopback endpoint

Validate settings at the edge of your application. Keep passwords separate. Constructing a record directly is useful in tests where a driver needs to reject an invalid configuration.

```rustv
use std db;

fn main() -> result<unit> {
    let config = db.local(5432, "reader", "catalog", 30000)?;
    let expected = db.Config(5432, "reader", "catalog", 30000);
    if config != expected { return err("invalid settings"); }
    print(config.database);
    ok(())
}
```

```text
catalog
```

### `db.local`

Validate a TCP port from 1 through 65535 and a timeout of 1 through 300000 milliseconds. The database and user names must be nonempty, free of C0 and C1 controls and DEL, and at most 128 UTF-8 bytes each. PostgreSQL and MySQL use `127.0.0.1`.

### `db.Config`

Construct an unchecked record of port, user, database and timeout. The drivers validate it again before connecting.

## Choose a TLS endpoint

The following program validates the configuration offline. Use the resulting record with the [encrypted database calls](../databases.md#connect-with-verified-tls).

```rustv
use std db;

fn main() -> result<unit> {
    let peer = db.remote("sql.example.org", 5432, "reader", "catalog", 30000, none())?;
    if peer != db.Remote("sql.example.org", peer.config, none()) { return err("unexpected endpoint"); }
    print(peer.hostname);
    print(peer.config.database);
    ok(())
}
```

```text
sql.example.org
catalog
```

### `db.remote`

Pass a bare ASCII DNS name or IP literal, the four [local settings](#configure-a-loopback-endpoint) and an optional root certificate. Write IPv6 without brackets. Omit the URL scheme, credentials, port suffix and trailing dot. DNS names allow letters, digits and interior hyphens with a maximum of 63 bytes per label and 253 bytes overall. The last label cannot be all digits.

`none()` uses the bundled trust roots. `some(bytes)` selects one DER CA certificate of 1 through 65536 bytes in their place. Configuration checks its length. The TLS client parses the certificate when connecting.

### `db.Remote`

Construct an unchecked record of `hostname`, `config` and `authority`. The driver validates the record again before opening a socket. A password is a separate argument.

## Keep values out of SQL

Use a fixed SQL template for expressions. For identifiers chosen by an application, quote one segment at a time and check that the caller may access it. Provide the value separately for binding.

```rustv
use std db;

fn main() -> result<unit> {
    let dialect = db.Dialect::Postgres;
    let field = db.identifier(dialect, "title")?;
    let parameter = db.placeholder(dialect, 1)?;
    let sql = "SELECT " + field + " FROM books WHERE id = " + parameter;
    let unchecked = db.Statement(sql, [some("42")]);
    let checked = db.statement(unchecked.sql, unchecked.values)?;
    print(checked.sql);
    ok(())
}
```

```text
SELECT "title" FROM books WHERE id = $1
```

### `db.identifier`

Quote a 1 to 63 byte name made of ASCII letters, digits and underscores. A leading digit, qualified name, space or quote fails. SQL Server uses brackets, MySQL uses backticks and PostgreSQL and SQLite use double quotes.

### `db.placeholder`

Return the parameter marker at a one-based position up to 1024. PostgreSQL uses `$1`, SQL Server uses `@p1` and MySQL and SQLite use `?`.

### `db.Statement`

Pair arbitrary SQL text with ordered nullable values. Use `db.statement` to validate limits before handing it to another function.

### `db.statement`

Reject a blank statement, SQL over 256 KiB, more than 1024 parameters, zero bytes in the text or a combined size over 4 MiB. The wrapper preserves SQL syntax as supplied. The database parses it and checks parameter use. Keep untrusted data out of the SQL string.

## Create and edit records

Choose a table and key in application code. Put user input into the values. The update places the selector after all replacement values.

```rustv
use std db;

fn main() -> result<unit> {
    let dialect = db.Dialect::SqlServer;
    let add = db.insert_row(dialect, "books", ["id", "title"], [some("7"), some("Moss")])?;
    let read = db.select_by(dialect, "books", ["title"], "id", "7")?;
    let clear = db.update_by(dialect, "books", ["title"], [none()], "id", "7")?;
    let remove = db.delete_by(dialect, "books", "id", "7")?;
    for cmd in [add, read, clear, remove] { print(cmd.sql); }
    ok(())
}
```

```text
INSERT INTO [books] ([id], [title]) VALUES (@p1, @p2)
SELECT [title] FROM [books] WHERE [id] = @p1
UPDATE [books] SET [title] = @p1 WHERE [id] = @p2
DELETE FROM [books] WHERE [id] = @p1
```

### `db.insert_row`

Build an insert for one row. Supply the same number of columns and values. This and the other column-list builders require 1 to 1024 distinct names, ignoring ASCII case.

### `db.select_by`

Select named columns using a single equality predicate. The result may contain several rows. There is no implicit ordering or row limit.

### `db.update_by`

Assign new values to columns that match one key value. The selector takes the final parameter slot, leaving at most 1023 assignments. Every matching row may change.

### `db.delete_by`

Build a delete with one bound equality predicate. Choose a unique key if only one row should be removed.

## Distinguish missing data

A missing column is an error. A SQL null is a successful lookup with an absent value. An empty string remains an ordinary string.

```rustv
use std db;

fn main() -> result<unit> {
    let rows = db.Table(["title", "note"], [[some("Moss"), none()]], 1);
    let title = db.cell(rows, 0, "title")?;
    let note = db.cell(rows, 0, "note")?;
    let single = db.Table(["value"], [[note]], 1);
    print(option_unwrap_or(title, "untitled"));
    print(option_unwrap_or(db.scalar(single)?, "no note"));
    ok(())
}
```

```text
Moss
no note
```

### `db.Table`

Construct a table from column names, rows of nullable text and a command count. Keep every row the same width as the header.

### `db.cell`

Find a cell by zero-based row index and exact column label. Reject unknown or repeated labels, an out-of-range row or a row of the wrong width. Use SQL aliases to distinguish columns in a join.

### `db.scalar`

Require exactly one column, one row and one cell. Return the cell even when its value is null.
