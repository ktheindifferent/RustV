# SQL Server

[mssql.rv](mssql.rv) calls a configured Data API builder service. It sends JSON objects and keeps continuation requests on the configured origin. [tds_rpc.rv](tds_rpc.rv) and [tds_rows.rv](tds_rows.rv) encode and decode a subset of TDS 7.4. Native login, encryption and session ownership remain with the caller.

See the [API guide](../../../docs/api/mssql.md) for limits. Run `python3 tools/contracts.py stdlib.mssql --stage 2`. The HTTP service uses a temporary loopback listener. TDS tests use fixed and generated packets and require no SQL Server instance.
