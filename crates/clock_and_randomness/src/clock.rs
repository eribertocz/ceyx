//! The port of time: the trait `Clock` and the time limit built on it (ENG-4.2).

use std::fmt;
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::task::{Context, Poll};
use std::time::Duration;

use crate::instant::{MonotonicInstant, WallTime};

/// A source of wall time, monotonic time and waiting.
pub trait Clock: Send + Sync {
    /// The current wall time, in UTC.
    fn wall_time(&self) -> WallTime;

    /// The current instant of the clock that never goes back.
    fn monotonic(&self) -> MonotonicInstant;

    /// A future that ends once `duration` has passed on this clock's monotonic time, counted
    /// from this call.
    fn sleep(&self, duration: Duration) -> Sleep;
}

/// The wait that [`Clock::sleep`] gives: a boxed future that ends when its time has passed.
pub struct Sleep(Pin<Box<dyn Future<Output = ()> + Send>>);

impl Sleep {
    /// The wait that ends when `future` ends; for implementations of [`Clock`].
    pub fn new(future: impl Future<Output = ()> + Send + 'static) -> Self {
        Self(Box::pin(future))
    }
}

impl Future for Sleep {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        self.0.as_mut().poll(context)
    }
}

impl fmt::Debug for Sleep {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Sleep")
    }
}

/// The outcome of [`within`] when the limit passed before the work ended. It is not a failure:
/// each caller decides its code (PRF-4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeLimitExpired;

/// Runs `work` with a time limit of `limit` on `clock`.
///
/// # Errors
///
/// [`TimeLimitExpired`] when `limit` passed on `clock` before `work` ended. The work wins a
/// tie: it is polled before the limit.
pub async fn within<T>(
    clock: &dyn Clock,
    limit: Duration,
    work: impl Future<Output = T> + Send,
) -> Result<T, TimeLimitExpired> {
    let mut work = pin!(work);
    let mut limit = clock.sleep(limit);
    poll_fn(|context| {
        if let Poll::Ready(value) = work.as_mut().poll(context) {
            return Poll::Ready(Ok(value));
        }
        Pin::new(&mut limit)
            .poll(context)
            .map(|()| Err(TimeLimitExpired))
    })
    .await
}
