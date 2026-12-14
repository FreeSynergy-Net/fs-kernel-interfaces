//! Two futures at the same time on one thread, for the rules of simultaneous calls.
//!
//! Pattern: Test helper (a poll in turns, no runtime needed).

use std::future::Future;
use std::task::Poll;

/// Run two futures at the same time on one thread (polled in turns), for the rules of simultaneous calls.
///
/// # Panics
/// Never in practice: it returns only when both are ready.
pub(crate) async fn both<A, B>(a: impl Future<Output = A>, b: impl Future<Output = B>) -> (A, B) {
    let (mut a, mut b) = (Box::pin(a), Box::pin(b));
    let (mut ra, mut rb) = (None, None);
    std::future::poll_fn(|cx| {
        if ra.is_none()
            && let Poll::Ready(v) = a.as_mut().poll(cx)
        {
            ra = Some(v);
        }
        if rb.is_none()
            && let Poll::Ready(v) = b.as_mut().poll(cx)
        {
            rb = Some(v);
        }
        if ra.is_some() && rb.is_some() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
    (ra.expect("a is ready"), rb.expect("b is ready"))
}
