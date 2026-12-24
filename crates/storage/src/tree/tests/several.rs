//! Reads made several at once (STO-5.16, STO-12.7, ENG-4.1).

use std::sync::atomic::{AtomicUsize, Ordering};

use ceyx_contracts::error::Failure;

use super::super::{ReadFuture, Several};

/// Reads the numbers below `count`, the later ones answering first, and answers what came and
/// the most reads that were in flight at once. The read `fails` fails.
async fn read(
    count: usize,
    fails: Option<usize>,
    at_most: Option<usize>,
) -> (Vec<Result<usize, Failure>>, usize) {
    let (now, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let reads = (0..count).map(|number| -> ReadFuture<'_, usize> {
        let (now, most) = (&now, &most);
        Box::pin(async move {
            most.fetch_max(now.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            for _ in 0..(count - number) % 7 {
                tokio::task::yield_now().await;
            }
            now.fetch_sub(1, Ordering::SeqCst);
            if fails == Some(number) {
                Err(Failure::internal())
            } else {
                Ok(number)
            }
        })
    });
    let mut reads = match at_most {
        Some(most) => Several::at_most(most, reads),
        None => Several::new(reads),
    };
    let mut answers = Vec::new();
    while let Some(answer) = reads.next().await {
        answers.push(answer);
    }
    assert!(reads.next().await.is_none());
    (answers, most.load(Ordering::SeqCst))
}

#[tokio::test]
async fn sto_12_7_the_answers_come_in_the_order_of_the_list_with_at_most_64_reads_at_once() {
    let (answers, most) = read(1_000, None, None).await;
    let numbers: Vec<usize> = answers.into_iter().map(Result::unwrap).collect();
    assert_eq!(numbers, (0..1_000).collect::<Vec<_>>());
    assert_eq!(most, 64);
    let (none, _) = read(0, None, None).await;
    assert!(none.is_empty());
}

#[tokio::test]
async fn sto_12_7_a_read_that_fails_is_answered_at_its_place() {
    let (answers, _) = read(10, Some(4), None).await;
    let failed: Vec<bool> = answers.iter().map(Result::is_err).collect();
    let expected: Vec<bool> = (0..10).map(|number| number == 4).collect();
    assert_eq!(failed, expected);
}

#[tokio::test]
async fn sto_11_17_no_more_answers_are_held_than_the_caller_says() {
    for most in [1, 3, 8] {
        let started = AtomicUsize::new(0);
        let reads = (0..50_usize).map(|number| -> ReadFuture<'_, usize> {
            started.fetch_add(1, Ordering::SeqCst);
            Box::pin(async move { Ok(number) })
        });
        let mut reads = Several::at_most(most, reads);
        for given in 1..=50_usize {
            assert_eq!(reads.next().await.unwrap().unwrap(), given - 1);
            let held = started.load(Ordering::SeqCst) - given;
            assert!(held < most, "{held} held besides the one given");
        }
        assert!(read(100, None, Some(most)).await.1 <= most);
    }
}
