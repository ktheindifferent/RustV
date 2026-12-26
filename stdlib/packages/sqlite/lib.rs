// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
//! A single read transaction on an existing SQLite file, off the async executor.

use rusqlite::{
    config::DbConfig, hooks::AuthContext, params_from_iter, types::ValueRef, Connection, OpenFlags,
};
use rustv_modules::json::Value;
use rustv_std::{prelude::TaskFuture, worker, RvList};

#[path = "../../sqlite.rs"]
mod binding;
use binding::{rustv as policy, Mode};
use std::collections::BTreeMap;
use std::{error::Error, fs, path::PathBuf, time::Duration};

type ReadResult<T> = Result<T, Box<dyn Error>>;

#[derive(Clone)]
pub struct Snapshot {
    pub p_application_id: u64,
    pub p_user_version: u64,
    pub p_rows: RvList<Value>,
}

fn cell(value: ValueRef<'_>) -> ReadResult<Value> {
    Ok(match value {
        ValueRef::Null => Value::default(),
        ValueRef::Integer(number) => Value::from(number),
        ValueRef::Real(number) => Value::try_from(number).map_err(|_| "non-finite SQLite real")?,
        ValueRef::Text(bytes) => Value::from(std::str::from_utf8(bytes)?.to_owned()),
        ValueRef::Blob(_) => return Err("use hex() to select a binary column as text".into()),
    })
}

fn read(
    path: PathBuf,
    sql: String,
    parameters: RvList<Value>,
    max_rows: u64,
    max_bytes: u64,
) -> ReadResult<Snapshot> {
    if !fs::symlink_metadata(&path)?.is_file() {
        return Err("expected a regular SQLite file".into());
    }
    // SQLite's NOFOLLOW applies to every component. Resolve only the parent
    // so Unix paths such as macOS /var/folders work without following a final link.
    let path = std::path::absolute(path)?;
    #[cfg(unix)]
    let path = path
        .parent()
        .ok_or("missing database directory")?
        .canonicalize()?
        .join(path.file_name().ok_or("missing database filename")?);
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY
        | OpenFlags::SQLITE_OPEN_NO_MUTEX
        | OpenFlags::SQLITE_OPEN_NOFOLLOW;
    let mut db = Connection::open_with_flags(path, flags)?;
    db.busy_timeout(Duration::from_secs(2))?;
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
    db.pragma_update(None, "query_only", true)?;
    db.authorizer(Some(|ctx: AuthContext<'_>| {
        binding::authorize(ctx, Mode::v_Snapshot, None)
    }))?;
    let transaction = db.transaction()?;
    let header = |field| {
        transaction
            .pragma_query_value(None, field, |row| row.get::<_, i32>(0))
            .map(|n| n as u32 as u64)
    };
    let application_id = header("application_id")?;
    let user_version = header("user_version")?;
    let mut statement = binding::statement(&transaction, &sql, true)?;
    let names = statement.column_names().map(str::to_owned).collect();
    let names = policy::rv__sql_columns(policy::RvList::new(names))?.into_vec();
    let bindings = parameters
        .elements()
        .map(|v| binding::parameter(v, None))
        .collect::<Result<Vec<_>, _>>()?;
    let mut cursor = statement.query(params_from_iter(bindings))?;
    let mut rows = Vec::new();
    policy::rv__sql_scan(max_rows, max_bytes, |room, remaining| {
        use policy::rv__SqlStep as Step;
        let Some(row) = cursor.next().map_err(|e| e.to_string())? else {
            return Ok(Step::v_End);
        };
        if !room {
            return Ok(Step::v_Row(None));
        }
        let mut object = BTreeMap::new();
        for (index, key) in names.iter().enumerate() {
            let raw = row.get_ref(index).map_err(|e| e.to_string())?;
            if let ValueRef::Text(bytes) = raw {
                policy::rv__sql_bytes(remaining, Some(bytes.len() as u64))?;
            }
            object.insert(key.clone(), cell(raw).map_err(|e| e.to_string())?);
        }
        let value = Value::from(object);
        let size = value.compact_len(remaining);
        rows.push(value);
        Ok(Step::v_Row(size))
    })?;
    drop(cursor);
    drop(statement);
    transaction.commit()?;
    Ok(Snapshot {
        p_application_id: application_id,
        p_user_version: user_version,
        p_rows: RvList::new(rows),
    })
}

/// Read the file header and one parameterized result set from the same snapshot.
pub fn read_snapshot(
    path: PathBuf,
    sql: String,
    parameters: RvList<Value>,
    max_rows: u64,
    max_bytes: u64,
) -> TaskFuture<Result<Snapshot, String>> {
    Box::pin(worker(move || {
        read(path, sql, parameters, max_rows, max_bytes).map_err(|e| e.to_string())
    }))
}
