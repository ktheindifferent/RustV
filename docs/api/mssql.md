# Access SQL Server

Use `std mssql` with [Microsoft Data API builder](https://learn.microsoft.com/en-us/azure/data-api-builder/concept/rest/overview) for SQL Server or Azure SQL. It requires a configured REST service. The module also provides a separate [TDS packet codec](#work-with-an-authenticated-tds-session) for applications that already own a database session.

## Read a page and continue

In an application, pass a configured service and use its next cursor. Here the example decodes an in-memory response and constructs a local client without connecting. Each network function in `browse` runs only when the application calls it.

```rustv
use std json;
use std mssql;

fn browse(mssql.Client service) -> result<mssql.Page> {
    let first = mssql.select_rows(service, "Books", ["id", "title"], 20, none())?;
    if let some(cursor) = first.after {
        return mssql.select_rows(service, "Books", ["id", "title"], 20, some(cursor));
    }
    mssql.get_row(service, "Books", "id", "7")
}

fn main() -> result<unit> {
    let service = mssql.client("http://127.0.0.1:5000/api", none(), 5000)?;
    let empty = mssql.Page([], none());
    let body = json.parse("{\"value\":[{\"id\":7}],\"nextLink\":\"?$after=more\"}")?;
    let page = mssql.page(body)?;
    if list_len(page.items) > list_len(empty.items) {
        print(option_unwrap_or(page.after, "last page"));
    }
    ok(())
}
```

```text
more
```

### `mssql.client`

Create a pool of up to four HTTP connections with a timeout of 1 through 300000 milliseconds. Pass a trusted HTTPS API root and optionally a bearer token. HTTP is accepted only without a token on `127.0.0.1`. Omit embedded credentials, queries and fragments. Choose the origin in trusted application configuration.

### `mssql.select_rows`

Read a page using `$first` from 1 through 1000. A nonempty list of up to 256 names supplies `$select`. Pass `after` from the previous page for `$after`. Only an opaque cursor is reused. The next request always targets the configured service.

### `mssql.get_row`

Read one entity by a single key name and value. Use an unreserved ASCII path segment of 1 through 256 bytes for the value. Dot segments are rejected. A non-success HTTP response, including a 404, returns an error.

### `mssql.Page`

Pair a list of JSON values with an optional continuation token. A successful empty HTTP response returns a page with no items or token.

### `mssql.page`

Decode a JSON object containing a `value` array with at most 65536 items. An optional `nextLink` must contain exactly one nonempty `$after` parameter. The decoder discards the origin and other parameters.

## Send changes and call a procedure

These functions take a configured service. The main program validates the object locally. It never modifies a database. The caller is responsible for checking authorization and the service's entity definitions.

```rustv
use std json;
use std mssql;

fn add(mssql.Client service, json.Value book) -> result<mssql.Page> {
    mssql.insert_row(service, "Books", book)
}

fn edit(mssql.Client service, text id, json.Value patch) -> result<mssql.Page> {
    mssql.update_row(service, "Books", "id", id, patch)
}

fn remove(mssql.Client service, text id) -> result<mssql.Page> {
    mssql.delete_row(service, "Books", "id", id)
}

fn find(mssql.Client service, json.Value params) -> result<mssql.Page> {
    mssql.procedure(service, "FindBooks", params)
}

fn main() -> result<unit> {
    let book = json.parse("{\"title\":\"Oak\"}")?;
    print(json.encode(book));
    ok(())
}
```

```text
{"title":"Oak"}
```

### `mssql.insert_row`

POST one JSON object to an exposed entity. Object bodies for inserts, updates and procedures must encode to at most 4 MiB. HTTP responses are capped at 16 MiB.

### `mssql.update_row`

PATCH named fields of an existing row with `If-Match: *`. A missing row should fail instead of being inserted. This header does not check a particular version.

### `mssql.delete_row`

DELETE at the path for a single key. Use the service's primary key name and an unreserved value. An HTTP 204 yields an empty page.

### `mssql.procedure`

POST an object of named parameters to a procedure exposed for [REST execution](https://learn.microsoft.com/en-us/azure/data-api-builder/concept/rest/stored-procedures). Use a procedure that returns a compatible response.

## Work with an authenticated TDS session

Use the binary helpers only when the application already manages protocol negotiation, authenticated transport and encryption. They do not open a connection. This example builds request packets and decodes an independent, synthetic DONE response.

```rustv
use std db;
use std mssql;

fn main() -> result<unit> {
    let query = db.statement("SELECT @p1", [some("Moss")])?;
    let packets = mssql.rpc(query, 4096)?;
    let done = hex"0401001500000100fd100000000200000000000000";
    let result_table = mssql.reply([done])?;
    print(int_text(list_len(packets)) + " packet");
    print(int_text(result_table.affected) + " affected");
    ok(())
}
```

```text
1 packet
2 affected
```

### `mssql.rpc`

Encode [TDS 7.4](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tds/619c43b6-9495-4a58-9e49-a4950db245b3) RPC packets for `sp_executesql` on an idle auto-commit session. Use its negotiated packet size from 512 through 32767. Bind at most 128 nullable `nvarchar(4000)` parameters named `@p1` onwards. Each value and the SQL text must fit 4000 UTF-16 code units.

### `mssql.reply`

Check the order, session ID, lengths and end marker of a complete response, up to 16 MiB in 32768 packets. Decode at most one row set with integer, bit, finite floating-point, bounded Unicode or bounded binary fields. Binary values use hexadecimal. Errors, unsupported tokens or field types, missing completion and trailing data fail.
