# MySQL and MariaDB

[mysql.rv](mysql.rv) encodes prepared statements, checks packet sequence numbers and limits the result to one set. [mysql_auth.rv](mysql_auth.rv) negotiates the login plugin. [mysql_rows.rv](mysql_rows.rv) reads the column metadata and converts the binary row format to nullable text.

See the [API guide](../../../docs/api/mysql.md) for plugin and transport restrictions. Run `python3 tools/contracts.py stdlib.mysql --stage 2` for packet, transaction, login and typed row checks. See the [live test](../../../tests/stages/database/mysql_live.rv) for a temporary InnoDB table.
