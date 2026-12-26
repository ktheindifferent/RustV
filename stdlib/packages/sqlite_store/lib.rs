// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
//! Bounded transactions for application-owned SQLite databases.
//! SQL comes from the application. Bind data separately.

use rusqlite::{
    config::DbConfig,
    hooks::{AuthContext, Authorization},
    params_from_iter, Connection, OpenFlags,
};
use rustv_modules::json::Value;
use rustv_std::{prelude::TaskFuture, worker, RvList};

#[path = "../../sqlite.rs"]
mod binding;
use binding::{rustv as policy, Mode};

use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

type StoreResult<T> = Result<T, Box<dyn Error>>;

#[derive(Clone)]
pub struct Change(policy::rv__SqlCommand<RvList<Value>>);

#[derive(Clone)]
pub struct Receipt {
    pub p_changes: RvList<u64>,
    pub p_last_insert_ids: RvList<Value>,
    pub p_total_changes: u64,
}

/// Describe one parameterized change and its exact expected affected row count.
pub fn change(sql: String, parameters: RvList<Value>, expected: u64) -> Change {
    let count = parameters.len() as u64;
    Change(policy::rv__sql_command(sql, parameters, count, expected))
}

fn connect(path: &Path) -> StoreResult<Connection> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err("expected a regular SQLite file".into());
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
        | OpenFlags::SQLITE_OPEN_NO_MUTEX
        | OpenFlags::SQLITE_OPEN_NOFOLLOW
        | OpenFlags::SQLITE_OPEN_PRIVATE_CACHE;
    let mut db = Connection::open_with_flags(path, flags)?;
    db.busy_timeout(Duration::from_secs(1))?;
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    db.pragma_update(None, "foreign_keys", true)?;
    db.pragma_update(None, "synchronous", "FULL")?;
    let start = Instant::now();
    db.progress_handler(
        10_000,
        Some(move || start.elapsed() >= Duration::from_secs(5)),
    )?;
    Ok(db)
}

// This function owns the connection. Closing it rolls back an unfinished
// transaction, including on a failed commit. Only the wrapper may end it.
fn commit(
    mut db: Connection,
    app: u32,
    version: u32,
    schema: Option<RvList<String>>,
    changes: RvList<Change>,
) -> StoreResult<Receipt> {
    db.execute_batch("BEGIN IMMEDIATE")?;
    let header = |name| {
        db.pragma_query_value(None, name, |row| row.get::<_, i32>(0))
            .map(|n| n as u32)
    };
    let actual = (header("application_id")?, header("user_version")?);
    policy::rv__sql_header(
        schema.is_some(),
        app.into(),
        version.into(),
        actual.0.into(),
        actual.1.into(),
    )?;
    let mut remaining = policy::rv__sql_limit();
    if let Some(schema) = schema {
        db.pragma_update(None, "application_id", app as i32)?;
        db.pragma_update(None, "user_version", version as i32)?;
        let created = Arc::new(AtomicBool::new(false));
        let check = Arc::clone(&created);
        db.authorizer(Some(move |ctx: AuthContext<'_>| {
            binding::authorize(ctx, Mode::v_Schema, Some(&check))
        }))?;
        let schema = schema.as_slice();
        remaining = policy::rv__sql_schema(
            schema.len() as u64,
            |i| schema[i as usize].len() as u64,
            |i| {
                created.store(false, Ordering::Relaxed);
                let mut ddl = binding::statement(&db, &schema[i as usize], false)?;
                if !created.load(Ordering::Relaxed) {
                    return Err("expected CREATE TABLE or CREATE INDEX".into());
                }
                ddl.execute([]).map_err(|e| e.to_string())?;
                Ok(())
            },
        )?;
    }
    db.authorizer(Some(|ctx: AuthContext<'_>| {
        binding::authorize(ctx, Mode::v_Write, None)
    }))?;
    let start = db.total_changes();
    let changes = changes.as_slice();
    let receipt = policy::rv__sql_write(
        changes.len() as u64,
        remaining,
        |i| changes[i as usize].0.p_input.clone(),
        |i, budget| {
            let item = &changes[i as usize].0;
            let params = item.p_values.as_slice();
            let mut values = Vec::with_capacity(params.len());
            let left = policy::rv__sql_prepare(
                item.p_input.p_bindings,
                item.p_octets,
                budget,
                |slot, mut left| {
                    let arg = binding::parameter(params[slot as usize].clone(), Some(&mut left))?;
                    values.push(arg);
                    Ok(left)
                },
            )?;
            let mut stmt = binding::statement(&db, &item.p_sql, false)?;
            let count = stmt
                .execute(params_from_iter(values))
                .map_err(|e| e.to_string())?;
            Ok(policy::rv__SqlUpdate {
                p_remaining: left,
                p_affected: count as u64,
                p_total: db.total_changes() - start,
                p_id: db.last_insert_rowid(),
            })
        },
    )?;
    db.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)?;
    db.execute_batch("COMMIT")?;
    Ok(Receipt {
        p_changes: RvList::new(receipt.p_counts.into_vec()),
        p_last_insert_ids: RvList::new(
            receipt
                .p_ids
                .into_vec()
                .into_iter()
                .map(Value::from)
                .collect(),
        ),
        p_total_changes: receipt.p_total,
    })
}

fn run(
    path: PathBuf,
    application_id: u64,
    user_version: u64,
    schema: Option<RvList<String>>,
    changes: RvList<Change>,
) -> StoreResult<Receipt> {
    let app = u32::try_from(application_id)?;
    let version = u32::try_from(user_version)?;
    policy::rv__sql_request(
        app.into(),
        schema.is_some(),
        schema.as_ref().map_or(0, RvList::len) as u64,
        changes.len() as u64,
    )?;
    let path = std::path::absolute(path)?;
    let directory = path.parent().ok_or("missing database directory")?;
    // NOFOLLOW applies to every path component. Resolve parent aliases such
    // as macOS /var, keeping the final component subject to NOFOLLOW.
    #[cfg(unix)]
    let directory = directory.canonicalize()?;
    let path = directory.join(path.file_name().ok_or("missing database filename")?);
    if schema.is_some() {
        // A database that lost its main file may still have recovery data.
        // Refuse to publish the staged database on top of that name.
        policy::rv__sql_sidecars(|suffix| {
            let mut sibling = path.as_os_str().to_owned();
            sibling.push(suffix);
            match fs::symlink_metadata(sibling) {
                Ok(_) => Ok(true),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
                Err(e) => Err(e.to_string()),
            }
        })?;
        let staged = rustv_temp::NamedFile::new_in(directory)?;
        let receipt = commit(connect(staged.path())?, app, version, schema, changes)?;
        staged.persist_noclobber(path)?;
        Ok(receipt)
    } else {
        commit(connect(&path)?, app, version, None, changes)
    }
}

/// Create a new database with tables, indexes and optional initial rows. Never replace a path.
pub fn create(
    path: PathBuf,
    application_id: u64,
    user_version: u64,
    schema: RvList<String>,
    changes: RvList<Change>,
) -> TaskFuture<Result<Receipt, String>> {
    Box::pin(worker(move || {
        run(path, application_id, user_version, Some(schema), changes).map_err(|e| e.to_string())
    }))
}

/// Check the database header and apply all changes inside one immediate transaction.
pub fn apply(
    path: PathBuf,
    application_id: u64,
    user_version: u64,
    changes: RvList<Change>,
) -> TaskFuture<Result<Receipt, String>> {
    Box::pin(worker(move || {
        run(path, application_id, user_version, None, changes).map_err(|e| e.to_string())
    }))
}
