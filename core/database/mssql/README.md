# SQL Server

Use [`std mssql`](../../../docs/api/mssql.md) in the full SDK with SQL
Server authentication over verified TLS or a Data API builder service.

| Source | Responsibility |
| --- | --- |
| [tds_session.rv](tds_session.rv) | Manage one request at a time, enforce packet limits and track transaction identifiers. |
| [tds_login.rv](tds_login.rv) | Encode LOGIN7 after [TDS negotiation](../../net/net_tds.rv), then validate the login acknowledgement and server settings. |
| [tds_rpc.rv](tds_rpc.rv) | Send bound values separately from SQL and check the response packet envelope. |
| [tds_rows.rv](tds_rows.rv) | Check metadata, row boundaries, NULL bitmaps and final status. |
| [tds_values.rv](tds_values.rv) | Decode exact decimals, times, GUIDs, character sets and chunked large values. |
| [mssql.rv](mssql.rv) | Call the REST service and keep continuation requests on the configured origin. |

Run `python3 tools/contracts.py stdlib.mssql stdlib.tds_session stdlib.net_tds --stage 2`.
The offline tests use synthetic packets and loopback peers. The [live fixture](../../../tests/stages/database/)
requires an explicit disposable SQL Server and a dedicated user.
