// SPDX-License-Identifier: GPL-3.0-only
//! Shared, bounded channels. A losing select branch must leave its message queued.
use rustv_std::RvList;
use std::{
    future::{poll_fn, Future},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    task::Poll,
    time::Duration,
};
use tokio::sync::{mpsc, watch, Mutex};
use tokio::time::Instant;

#[derive(Clone)]
pub struct Cancellation(Arc<Signal>);

struct Signal {
    stopped: watch::Sender<bool>,
    parent: Option<Cancellation>,
    deadline: Option<Instant>,
}

impl Drop for Signal {
    fn drop(&mut self) {
        // Iteratively release long, otherwise unreferenced ancestor chains.
        while let Some(Cancellation(parent)) = self.parent.take() {
            let Some(mut signal) = Arc::into_inner(parent) else {
                break;
            };
            self.parent = signal.parent.take();
        }
    }
}

impl Cancellation {
    pub(super) fn new() -> Self {
        Self::branch(None, None)
    }

    fn branch(parent: Option<Cancellation>, deadline: Option<Instant>) -> Self {
        // Store the effective absolute deadline, so waiting on a deep chain
        // only needs one timer. A child can never extend the parent's budget.
        let inherited = parent.as_ref().and_then(|p| p.0.deadline);
        let deadline = deadline.into_iter().chain(inherited).min();
        Self(Arc::new(Signal {
            stopped: watch::channel(false).0,
            parent,
            deadline,
        }))
    }

    fn lineage(&self) -> impl Iterator<Item = &Self> {
        std::iter::successors(Some(self), |token| token.0.parent.as_ref())
    }

    pub(crate) fn stopped(&self) -> bool {
        self.0.deadline.is_some_and(|at| Instant::now() >= at)
            || self.lineage().any(|token| *token.0.stopped.borrow())
    }

    pub(super) fn cancel(&self) -> bool {
        !self.stopped() && !self.0.stopped.send_replace(true)
    }

    async fn local(&self) {
        // Subscribe before checking the current value so early and racing signals
        // both work. This sender remains alive for the duration of the wait.
        let mut state = self.0.stopped.subscribe();
        let _ = state.wait_for(|v| *v).await;
    }

    pub(crate) async fn wait(&self) {
        if let Some(at) = self.0.deadline {
            tokio::select! {
                biased;
                _ = expires(at) => (),
                _ = self.signalled() => (),
            }
        } else {
            self.signalled().await;
        }
    }

    async fn signalled(&self) {
        if self.0.parent.is_none() {
            return self.local().await;
        }
        if self.stopped() {
            return;
        }
        // Listen directly. No background forwarding tasks or retained children.
        let signals = self.lineage().map(|token| async move {
            token.local().await;
            Some(())
        });
        first_ready(signals, 0).await;
    }
}

pub async fn rv_cancellation() -> Cancellation {
    Cancellation::new()
}

pub async fn rv_child(parent: Cancellation) -> Cancellation {
    Cancellation::branch(Some(parent), None)
}

// Check the clock even when the timer wheel has not yet delivered its
// wakeup. Cancellation wins a tie with a message at the exact deadline.
async fn expires(at: Instant) {
    let sleep = tokio::time::sleep_until(at);
    tokio::pin!(sleep);
    poll_fn(|cx| {
        if Instant::now() >= at {
            Poll::Ready(())
        } else {
            sleep.as_mut().poll(cx)
        }
    })
    .await
}

pub async fn rv_deadline(parent: Cancellation, milliseconds: u64) -> Cancellation {
    let at = Instant::now().checked_add(Duration::from_millis(milliseconds));
    Cancellation::branch(Some(parent), at)
}

pub async fn rv_cancel(token: Cancellation) -> bool {
    token.cancel()
}

pub async fn rv_is_cancelled(token: Cancellation) -> bool {
    token.stopped()
}

pub async fn rv_wait_cancelled(token: Cancellation) {
    let _wait = rustv_std::trace::waiting("task.wait_cancelled", || None);
    token.wait().await;
}

pub type Sender<T = String> = mpsc::Sender<T>;

struct Inbox<T> {
    queue: Mutex<mpsc::Receiver<T>>,
    closing: Cancellation,
    first: AtomicUsize,
}

pub struct Receiver<T = String>(Arc<Inbox<T>>);

impl<T> Clone for Receiver<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

#[derive(Clone)]
pub struct Channel<T = String> {
    pub p_sender: Sender<T>,
    pub p_receiver: Receiver<T>,
}

#[derive(Clone)]
pub struct Selected<T> {
    pub p_index: u64,
    pub p_value: T,
}

pub async fn rv_channel(capacity: u64) -> Result<Channel, String> {
    rv_channel_of(capacity).await
}

pub async fn rv_channel_of<T>(capacity: u64) -> Result<Channel<T>, String> {
    let n = super::task_cache::state::rv__channel_capacity(
        capacity,
        usize::MAX as u64,
        tokio::sync::Semaphore::MAX_PERMITS as u64,
    )? as usize;
    let (sender, receiver) = mpsc::channel(n);
    Ok(Channel {
        p_sender: sender,
        p_receiver: Receiver(Arc::new(Inbox {
            queue: Mutex::new(receiver),
            closing: Cancellation::new(),
            first: AtomicUsize::new(0),
        })),
    })
}

pub async fn rv_send<T>(sender: Sender<T>, value: T) -> Result<(), String> {
    let _wait = rustv_std::trace::waiting("task.send", || {
        Some((sender.max_capacity() - sender.capacity(), sender.max_capacity()))
    });
    sender.send(value).await.map_err(|e| e.to_string())
}

pub async fn rv_try_send<T>(sender: Sender<T>, value: T) -> Result<bool, String> {
    match sender.try_send(value) {
        Ok(()) => Ok(true),
        Err(mpsc::error::TrySendError::Full(_)) => Ok(false),
        Err(mpsc::error::TrySendError::Closed(_)) => Err("channel closed".into()),
    }
}

/// Time covers queueing for capacity. A timeout drops the waiter without
/// removing a value already in the queue or enqueuing this one later.
pub async fn rv_send_timeout<T>(
    sender: Sender<T>,
    value: T,
    milliseconds: u64,
) -> Result<bool, String> {
    if milliseconds == 0 {
        return rv_try_send(sender, value).await;
    }
    let _wait = rustv_std::trace::waiting("task.send_timeout", || {
        Some((sender.max_capacity() - sender.capacity(), sender.max_capacity()))
    });
    match sender
        .send_timeout(value, Duration::from_millis(milliseconds))
        .await
    {
        Ok(()) => Ok(true),
        Err(mpsc::error::SendTimeoutError::Timeout(_)) => Ok(false),
        Err(mpsc::error::SendTimeoutError::Closed(_)) => Err("channel closed".into()),
    }
}

pub async fn rv_wait_cancelled_timeout(token: Cancellation, milliseconds: u64) -> bool {
    tokio::time::timeout(Duration::from_millis(milliseconds), token.wait())
        .await
        .is_ok()
}

pub async fn rv_send_until<T>(
    sender: Sender<T>,
    value: T,
    token: Cancellation,
) -> Result<bool, String> {
    tokio::select! {
        biased;
        _ = token.wait() => Ok(false),
        sent = rv_send(sender, value) => sent.map(|_| true),
    }
}

pub async fn rv_close<T>(receiver: Receiver<T>) {
    // An idle receive may own the lock. Wake it before waiting for exclusive access.
    receiver.0.closing.cancel();
    receiver.0.queue.lock().await.close();
}

pub async fn rv_receive<T>(receiver: Receiver<T>) -> Option<T> {
    let _wait = rustv_std::trace::waiting("task.receive", || {
        receiver.0.queue.try_lock().ok().map(|q| (q.len(), q.max_capacity()))
    });
    let mut queue = receiver.0.queue.lock().await;
    // The lock gives this future the only receive right. A buffered
    // message will stay available until drained, even after close. Keep
    // recv's cooperative scheduling budget but skip the watch waiter.
    if !queue.is_empty() {
        if receiver.0.closing.stopped() {
            queue.close();
        }
        return queue.recv().await;
    }
    tokio::select! {
        biased;
        _ = receiver.0.closing.local() => {
            queue.close();
            queue.recv().await
        },
        message = queue.recv() => message,
    }
}

pub async fn rv_try_receive<T>(receiver: Receiver<T>) -> Result<Option<T>, String> {
    let Ok(mut queue) = receiver.0.queue.try_lock() else {
        return Ok(None);
    };
    match queue.try_recv() {
        Ok(value) => Ok(Some(value)),
        Err(mpsc::error::TryRecvError::Empty) => Ok(None),
        Err(mpsc::error::TryRecvError::Disconnected) => Err("channel closed".into()),
    }
}

pub async fn rv_receive_timeout<T>(receiver: Receiver<T>, milliseconds: u64) -> Option<T> {
    tokio::time::timeout(Duration::from_millis(milliseconds), rv_receive(receiver))
        .await
        .ok()
        .flatten()
}

pub async fn rv_receive_until<T>(receiver: Receiver<T>, token: Cancellation) -> Option<T> {
    tokio::select! {
        biased;
        _ = token.wait() => None,
        message = rv_receive(receiver) => message,
    }
}

// Each wait owns its registration. Dropping the selection unregisters
// every loser, including the ancestors of a cancelled child token.
async fn first_ready<T, F: Future<Output = Option<T>>>(
    futures: impl Iterator<Item = F>,
    first: usize,
) -> Option<Selected<T>> {
    use super::task_cache::state::{rv__sweep, rv__Sweep as Sweep};
    let mut waits: Vec<_> = futures.map(|work| Some(Box::pin(work))).collect();
    poll_fn(|cx| {
        let mut received = None;
        let choice = rv__sweep(first as u64, waits.len() as u64, |index| {
            let slot = &mut waits[index as usize];
            match slot.as_mut()?.as_mut().poll(cx) {
                Poll::Ready(Some(value)) => {
                    received = Some(value);
                    Some(true)
                }
                Poll::Ready(None) => {
                    *slot = None;
                    None
                }
                Poll::Pending => Some(false),
            }
        });
        match choice {
            Sweep::v_Closed => Poll::Ready(None),
            Sweep::v_Waiting => Poll::Pending,
            Sweep::v_Ready(index) => Poll::Ready(Some(Selected {
                p_index: index,
                p_value: received.expect("ready input"),
            })),
        }
    })
    .await
}

pub async fn rv_select<T>(receivers: RvList<Receiver<T>>) -> Option<Selected<T>> {
    // Rotate once per call. The same call keeps its starting position
    // across wakeups, even when another select polls the same queues.
    static FIRST: AtomicUsize = AtomicUsize::new(0);
    if receivers.len() == 0 {
        return None;
    }
    let start = FIRST.fetch_add(1, Ordering::Relaxed);
    first_ready(receivers.elements().map(rv_receive), start).await
}

pub async fn rv_select_timeout<T>(
    receivers: RvList<Receiver<T>>,
    milliseconds: u64,
) -> Option<Selected<T>> {
    tokio::time::timeout(Duration::from_millis(milliseconds), rv_select(receivers))
        .await
        .ok()
        .flatten()
}

pub async fn rv_select_until<T>(
    receivers: RvList<Receiver<T>>,
    token: Cancellation,
) -> Option<Selected<T>> {
    tokio::select! {
        biased;
        _ = token.wait() => None,
        message = rv_select(receivers) => message,
    }
}

#[derive(Clone)]
pub struct Choice<T, U> {
    pub p_left: Option<T>,
    pub p_right: Option<U>,
    pub p_cancelled: bool,
    pub p_timed_out: bool,
    pub p_closed: bool,
}

// Poll in the selected order. A closed queue is disabled for the remainder
// of the wait. A successful receive must stop polling immediately.
async fn pair<T, U>(left: Receiver<T>, right: Receiver<U>) -> (Option<T>, Option<U>) {
    tokio::select! {
        biased;
        Some(value) = rv_receive(left) => (Some(value), None),
        Some(value) = rv_receive(right) => (None, Some(value)),
        else => (None, None),
    }
}

pub async fn rv_select_pair<T, U>(
    left: Receiver<T>,
    right: Receiver<U>,
    token: Cancellation,
    milliseconds: u64,
) -> Choice<T, U> {
    let at = Instant::now().checked_add(Duration::from_millis(milliseconds));
    let queues = async {
        if left.0.first.fetch_add(1, Ordering::Relaxed) % 2 == 0 {
            pair(left, right).await
        } else {
            let (b, a) = pair(right, left).await;
            (a, b)
        }
    };
    let timer = async {
        match at {
            Some(at) => expires(at).await,
            None => std::future::pending().await,
        }
    };
    let mut result = Choice {
        p_left: None,
        p_right: None,
        p_cancelled: false,
        p_timed_out: false,
        p_closed: false,
    };
    tokio::select! {
        biased;
        _ = token.wait() => result.p_cancelled = true,
        _ = timer => result.p_timed_out = true,
        (a, b) = queues => {
            result.p_closed = a.is_none() && b.is_none();
            result.p_left = a;
            result.p_right = b;
        }
    }
    rustv_std::test_clock::selected(if result.p_cancelled {
        "cancelled"
    } else if result.p_timed_out {
        "timer"
    } else if result.p_closed {
        "closed"
    } else if result.p_left.is_some() {
        "left"
    } else {
        "right"
    });
    result
}
