// SPDX-License-Identifier: GPL-3.0-only
//! Drive two borrowed test futures together on the caller's runtime.
//! Retain each result across suspension without polling a completed input.
use std::future::{poll_fn, Future};
use std::task::Poll;

pub async fn both<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let mut first = std::pin::pin!(a);
    let mut second = std::pin::pin!(b);
    let (mut left, mut right) = (None, None);
    poll_fn(|cx| {
        if left.is_none() {
            if let Poll::Ready(value) = first.as_mut().poll(cx) {
                left = Some(value);
            }
        }
        if right.is_none() {
            if let Poll::Ready(value) = second.as_mut().poll(cx) {
                right = Some(value);
            }
        }
        if left.is_some() && right.is_some() {
            Poll::Ready((left.take().unwrap(), right.take().unwrap()))
        } else {
            Poll::Pending
        }
    }).await
}
