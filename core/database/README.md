# Database modules

Import [`std db`](../../docs/api/db.md) for checked identifiers, SQL templates, nullable values and result tables. The driver is a separate import. See [Connect to databases](../../docs/databases.md) for settings and transport limits.

| Source | Responsibility |
| --- | --- |
| [db.rv](db.rv) | Validate settings and construct parameterized statements. Check row shape and result column names. |
| [db_client.rv](db_client.rv) | Shared transport for PostgreSQL and MySQL with [verified TLS or trusted loopback](../../docs/databases.md#choose-a-connection). Charge reads to the same deadline and cap result sizes. |
| [sqlite_policy.rv](sqlite_policy.rv) | Check SQLite scalar bindings, operation permissions and byte and row limits for both SDK packages. |
| [postgres](postgres/) | PostgreSQL startup, SCRAM and extended text queries. |
| [mysql](mysql/) | MySQL and MariaDB authentication, statement preparation and binary rows. |
| [mssql](mssql/) | SQL Server through a REST service or a caller-managed TDS session. |

The native SDK translates each driver with its private fragments in [mk/library.mk](../../mk/library.mk). Keep public names in the compiler registry and distinguish them from the private helpers beginning with `_`. SQLite file access lives in [the SDK packages](../../stdlib/packages/).

Run `python3 tools/contracts.py stdlib.db --stage 2` after building the compiler. The [optional server tests](../../tests/stages/database/) run separately.
