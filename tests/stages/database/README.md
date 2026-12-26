# Live database checks

These programs exercise the installed standard modules against a **disposable local database**. Ordinary [contracts](../../contracts/stdlib/) need no configured server. The live tests create temporary tables named `notes`, read and update them within the same session and exercise a rejected request.

1. Use a disposable PostgreSQL or MariaDB instance bound only to the trusted local machine. Use a dedicated account that can create temporary tables. For MySQL-compatible servers, use transactional InnoDB storage.
2. Put the connection settings in an ignored `.env` file for a separate test project. See [Connect to databases](../../../docs/databases.md) for the four keys and the authentication requirements. Pass only the path to the program.
3. From the RustV repository, choose the corresponding test. The programs do not read default credentials or select a default database.

```sh
build/rustv2 run tests/stages/database/pg_live.rv -- "$TEST_PROJECT/.env"
build/rustv2 run tests/stages/database/mysql_live.rv -- "$TEST_PROJECT/.env"
```

[pg_live.rv](pg_live.rv) checks authentication, result metadata, nulls, quotes, non-ASCII values, connection reuse and transaction execution. [mysql_live.rv](mysql_live.rv) also verifies signed and unsigned integers, decimal text and a leap-day date. Each program verifies a fresh connection after an intentional error. Keep the test project and server logs outside distributed artifacts.
