// SPDX-License-Identifier: GPL-3.0-only
//! Exercise the portable data profile with a temporary in-memory database.
use ipnet::IpNet;
use rusqlite::{Connection, backup::Backup};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[cfg(all(rustv_host, not(rustv_data)))]
compile_error!("the installed host compiler did not expose the data library profile");

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Observation {
    id: String,
    at: String,
    zone: String,
    network: IpNet,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let here = std::env::current_exe()?;
    assert!(tokio::fs::metadata(here).await?.is_file());
    let sample: Observation =
        serde_json::from_str(&std::env::args().nth(1).ok_or("missing record")?)?;
    assert_eq!(sample.at, "2021-07-01T02:00:00.250+02:00");
    assert_eq!(sample.zone, "Europe/Paris");
    assert_eq!(sample.network.to_string(), "192.0.2.0/24");
    let record = serde_json::to_string(&sample)?;
    let mut db = Connection::open_in_memory()?;
    db.progress_handler(100, Some(|| false))?;
    db.execute(
        "CREATE TABLE records (id INTEGER PRIMARY KEY, sample TEXT)",
        [],
    )?;
    for index in 1..=2_u64 {
        db.prepare_cached("INSERT INTO records VALUES (?1, ?2)")?
            .execute(rusqlite::params![index, record])?;
    }
    let mut copy = Connection::open_in_memory()?;
    Backup::new(&db, &mut copy)?.run_to_completion(8, Duration::from_millis(1), None)?;
    let row: String =
        copy.query_row("SELECT sample FROM records WHERE id = 2", [], |r| r.get(0))?;
    let actual: Observation = serde_json::from_str(&row)?;
    assert_eq!(actual, sample);
    tracing::info!(id = %actual.id, "round trip complete");
    Ok(())
}
