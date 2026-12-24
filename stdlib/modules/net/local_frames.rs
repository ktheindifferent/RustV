// SPDX-License-Identifier: GPL-3.0-only
// Framed transport shared by Unix sockets and Windows named pipes.
async fn bounded<T, E: std::fmt::Display>(
    ms: u64,
    operation: impl std::future::Future<Output = Result<T, E>>,
) -> Result<T, String> {
    if ms == 0 {
        return operation.await.map_err(|error| error.to_string());
    }
    tokio::time::timeout(Duration::from_millis(ms), operation)
        .await
        .map_err(|_| "local socket operation timed out".to_string())?
        .map_err(|error| error.to_string())
}

use crate::io::pipelines::rv__Peer as Peer;

async fn connect_with(
    timeout_ms: u64,
    open: impl AsyncFn() -> Result<Peer<LocalStream>, String>,
) -> Result<Option<LocalStream>, String> {
    let dial = crate::io::pipelines::rv_local_connect(async |delay| {
        if delay != 0 {
            tokio::time::sleep(Duration::from_millis(delay)).await;
        }
        open().await
    });
    bounded(timeout_ms, dial).await
}

pub async fn rv_local_timeout(stream: LocalStream, timeout_ms: u64) {
    stream.timeout_ms.store(timeout_ms, Ordering::Relaxed);
}

mod frames {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/io_frame.rs"));
}

pub async fn rv_local_write_line(stream: LocalStream, line: String) -> Result<(), String> {
    bounded(stream.timeout_ms.load(Ordering::Relaxed), async {
        let packet = frames::rustv::rv_local_write_line(line);
        let mut writer = stream.writer.lock().await;
        writer.write_all(packet.as_bytes()).await?;
        writer.flush().await
    })
    .await
}

pub async fn rv_local_read_line(
    stream: LocalStream,
    max_bytes: u64,
) -> Result<Option<String>, String> {
    bounded(stream.timeout_ms.load(Ordering::Relaxed), async {
        let mut reader = stream.reader.lock().await;
        let mut data = Vec::new();
        loop {
            let available = reader.fill_buf().await?;
            let part = frames::rustv::rv_local_read_line(
                max_bytes,
                data.len() as u64,
                data.last() == Some(&b'\r'),
                available.len() as u64,
                |i| available[i as usize].into(),
            )
            .map_err(io::Error::other)?;
            if part.p_empty_eof {
                return Ok(None);
            }
            data.extend_from_slice(&available[..part.p_copied as usize]);
            reader.consume(part.p_consumed as usize);
            if part.p_trim {
                data.pop();
            }
            if part.p_finished {
                break;
            }
        }
        String::from_utf8(data)
            .map(Some)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    })
    .await
}

// The thread can outlive the socket when standard input is blocked.
// Its owner closes the transport on EOF or on the first terminal error.
fn pump_stdin(mut write: impl FnMut(&[u8]) -> io::Result<usize>) {
    use io::Read;
    let mut input = io::stdin().lock();
    let mut block = [0u8; 8192];
    let _ = frames::rustv::rv_local_forward_stdin(block.len() as u64, |step| {
        let start = step.p_start as usize;
        let part = &mut block[start..start + step.p_count as usize];
        let result = if step.p_reading { input.read(part) } else { write(part) };
        match result {
            Ok(n) => Ok(Some(n as u64)),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    });
}
