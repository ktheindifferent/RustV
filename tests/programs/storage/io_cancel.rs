// SPDX-License-Identifier: GPL-3.0-only
//! Cancel after the callback has obtained a handle. Copies must expire and
//! the staged output must be removed even if the caller keeps the copy.
use rustv_modules::io;
use std::cell::RefCell;
use std::future::{pending, poll_fn, Future};
use std::path::PathBuf;
use std::sync::Arc;
use std::task::Poll;

async fn cancel_after<T>(
    slot: &RefCell<Option<T>>,
    operation: impl Future<Output = Result<(), String>>,
) -> T {
    let mut future = Box::pin(operation);
    poll_fn(|cx| {
        assert!(future.as_mut().poll(cx).is_pending());
        if slot.borrow().is_some() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
    drop(future);
    slot.take().unwrap()
}

// Hold one accept pending while another caller polls or waits with a
// short deadline. A named pipe must time out while waiting for its lock.
#[cfg(any(unix, windows))]
async fn concurrent_accept() {
    let folder = PathBuf::from("accept-test");
    std::fs::create_dir(&folder).unwrap();
    let address = folder.join("pipe");
    let server = io::rv_local_bind(address.clone()).await.unwrap().unwrap();
    let mut first = Box::pin(io::rv_local_accept(server.clone(), 10_000));
    poll_fn(|cx| {
        assert!(first.as_mut().poll(cx).is_pending());
        let mut check = Box::pin(io::rv_local_accept(server.clone(), 0));
        assert!(matches!(check.as_mut().poll(cx), Poll::Ready(Ok(None))));
        Poll::Ready(())
    })
    .await;
    assert!(io::rv_local_accept(server.clone(), 5).await.unwrap().is_none());
    drop(first);
    let client = io::rv_local_connect(address, 5000).await.unwrap().unwrap();
    let peer = io::rv_local_accept(server.clone(), 5000).await.unwrap().unwrap();
    // Accepted streams start unbounded. Changing the interval must not
    // disturb this read while a second caller times out on the reader lock.
    let mut reading = Box::pin(io::rv_local_read_line(peer.clone(), 8));
    poll_fn(|cx| {
        assert!(reading.as_mut().poll(cx).is_pending());
        Poll::Ready(())
    }).await;
    io::rv_local_timeout(peer.clone(), 5).await;
    let timed = io::rv_local_read_line(peer.clone(), 8).await.unwrap_err();
    assert_eq!(timed, "local socket operation timed out");
    io::rv_local_write_line(client.clone(), "first".into()).await.unwrap();
    assert_eq!(reading.await.unwrap().unwrap(), "first");

    // Resetting an interval likewise leaves a pending timer in place.
    let mut timed = Box::pin(io::rv_local_read_line(peer.clone(), 8));
    poll_fn(|cx| {
        assert!(timed.as_mut().poll(cx).is_pending());
        Poll::Ready(())
    }).await;
    io::rv_local_timeout(peer.clone(), 0).await;
    assert_eq!(timed.await.unwrap_err(), "local socket operation timed out");
    io::rv_local_write_line(client, "after".into()).await.unwrap();
    assert_eq!(io::rv_local_read_line(peer, 8).await.unwrap().unwrap(), "after");
    drop(server);
    std::fs::remove_dir(folder).unwrap();
}

fn main() {
    let file = PathBuf::from("protected");
    rustv_std::block_on(async {
        #[cfg(any(unix, windows))]
        concurrent_accept().await;
        let input = RefCell::new(None);
        let reader = cancel_after(
            &input,
            io::rv_with_reader(file.clone(), async |r| {
                input.replace(Some(r));
                pending().await
            }),
        )
        .await;
        assert!(io::rv_read_byte(reader).await.is_err());
        let output = RefCell::new(None);
        let writer = cancel_after(
            &output,
            io::rv_with_writer(file.clone(), async |w| {
                io::rv_write(w.clone(), Arc::from(&b"hidden"[..])).await?;
                output.replace(Some(w));
                pending().await
            }),
        )
        .await;
        assert!(io::rv_write(writer.clone(), Arc::from(&b"late"[..]))
            .await
            .is_err());
        assert!(io::rv_commit(writer).await.is_err());
    });
    assert_eq!(std::fs::read(file).unwrap(), b"original");
}
