//! The waits of an act tried again (CON-17.9).

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::error::Failure;

use super::super::{TRIED_FOR, Tries};
use super::code;

/// A clock whose sleeps end when a test advances it.
fn clock() -> Arc<ManualClock> {
    Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)))
}

/// Drives `wait` by steps of a millisecond of `clock`; answers how long it took and its outcome.
async fn driven(
    clock: &ManualClock,
    wait: impl Future<Output = Result<(), Failure>>,
) -> (Duration, Result<(), Failure>) {
    let began = clock.monotonic();
    let mut wait = std::pin::pin!(wait);
    loop {
        let ended = std::future::poll_fn(|context| {
            std::task::Poll::Ready(match wait.as_mut().poll(context) {
                std::task::Poll::Ready(ended) => Some(ended),
                std::task::Poll::Pending => None,
            })
        })
        .await;
        if let Some(ended) = ended {
            let took = clock.monotonic().duration_since(began).unwrap();
            return (took, ended);
        }
        clock.advance(Duration::from_millis(1));
    }
}

#[tokio::test]
async fn con_17_9_each_wait_is_drawn_up_to_twice_the_longest_before() {
    let clock = clock();
    // Each wait draws the most it may.
    let randomness = ScriptedRandomness::new(vec![255; 64]);
    let mut tries = Tries::new(&*clock, &randomness);
    for longest in [100, 200, 400, 800, 1_600] {
        let (took, ended) = driven(&clock, tries.wait()).await;
        assert_eq!((took, ended), (Duration::from_millis(longest), Ok(())));
    }
    let half = ScriptedRandomness::new([128, 0, 0, 0].repeat(4));
    let mut tries = Tries::new(&*clock, &half);
    let (took, _) = driven(&clock, tries.wait()).await;
    assert!(took.as_millis().abs_diff(50) <= 1, "{took:?}");
}

#[tokio::test]
async fn con_17_9_an_act_is_tried_for_30_seconds_and_then_answers_unavailable() {
    assert_eq!(TRIED_FOR, Duration::from_secs(30));
    let clock = clock();
    let randomness = ScriptedRandomness::new(vec![255; 256]);
    let began = clock.monotonic();
    let mut tries = Tries::new(&*clock, &randomness);
    let failure = loop {
        if let (_, Err(failure)) = driven(&clock, tries.wait()).await {
            break failure;
        }
    };
    assert_eq!(code(&failure), "CYX_STO_UNAVAILABLE");
    let passed = clock.monotonic().duration_since(began).unwrap();
    assert_eq!(passed, TRIED_FOR, "the last wait ends with the time");
}

#[tokio::test]
async fn con_17_9_a_turn_that_never_comes_is_waited_for_no_longer() {
    let clock = clock();
    let randomness = ScriptedRandomness::new(vec![0; 8]);
    let tries = Tries::new(&*clock, &randomness);
    assert_eq!(tries.turn(async { 7 }).await, Ok(7));
    let never = tries.turn(std::future::pending());
    let (took, ended) = driven(&clock, never).await;
    assert_eq!(took, TRIED_FOR);
    assert_eq!(code(&ended.unwrap_err()), "CYX_STO_UNAVAILABLE");
}
