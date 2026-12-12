//! The verdicts of STO-12.3 and STO-12.4 from what the run measured (STO-12.2).

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use crate::delayed_store::Requests;
use crate::report::Row;

/// An edit answered saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SavedEdit {
    /// The key of the edit.
    pub(crate) key: String,
    /// The server that answered it.
    pub(crate) server: usize,
    /// The place of its answer among the answers of that server, from 1.
    pub(crate) answer: u64,
}

/// What one author measured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AuthorTally {
    /// The number of the author, 1 to 50.
    pub(crate) number: usize,
    /// The draft of the author, an index of [`LoadTally::stored_keys`].
    pub(crate) draft: usize,
    /// Whether the draft is the shared one.
    pub(crate) shared: bool,
    /// The edits answered saved, in the order of their answers.
    pub(crate) saved: Vec<SavedEdit>,
    /// The saves answered `conflict`.
    pub(crate) conflicts: u64,
    /// The saves answered `conflict` whose "create" was made `Unclear`.
    pub(crate) conflicts_after_lost: u64,
    /// The codes of the saves that failed in the store.
    pub(crate) failures: Vec<String>,
    /// The time of every save.
    pub(crate) save_times: Vec<Duration>,
    /// The requests of the author.
    pub(crate) requests: Requests,
}

/// What the run measured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LoadTally {
    /// Every author.
    pub(crate) authors: Vec<AuthorTally>,
    /// The keys of the edits of every draft, in the order of its steps, read at the end.
    pub(crate) stored_keys: Vec<Vec<String>>,
    /// The codes of the failures of the store outside the saves: preparing the drafts and
    /// reading them at the end.
    pub(crate) failures: Vec<String>,
}

/// The bound of the 95th percentile of a save (STO-12.3).
const SAVE_BOUND: Duration = Duration::from_millis(200);

/// The hours in the 5 minutes of the run: what turns its counts into counts per hour.
const RUNS_PER_HOUR: u64 = 12;

/// How the edits of a draft compare with their answers.
#[derive(Debug, Default)]
struct DraftCheck {
    /// Edits answered saved that no step holds.
    lost: u64,
    /// Edits answered saved that more than one step holds.
    twice: u64,
    /// Edits held in another order than that of their answers on their server.
    out_of_order: u64,
    /// Edits held by a step but never answered saved.
    unanswered: u64,
}

/// Compares `stored`, the keys of the steps of a draft, with `saved`, the edits answered saved
/// on it.
fn check_draft(stored: &[String], saved: &[&SavedEdit]) -> DraftCheck {
    let mut check = DraftCheck::default();
    let mut held: BTreeMap<&str, u64> = BTreeMap::new();
    for key in stored {
        *held.entry(key.as_str()).or_default() += 1;
    }
    let answered: BTreeMap<&str, &SavedEdit> = saved
        .iter()
        .map(|edit| (edit.key.as_str(), *edit))
        .collect();
    for edit in saved {
        match held.get(edit.key.as_str()) {
            None => check.lost += 1,
            Some(1) => {}
            Some(_) => check.twice += 1,
        }
    }
    let mut last_answer: BTreeMap<usize, u64> = BTreeMap::new();
    for key in stored {
        let Some(edit) = answered.get(key.as_str()) else {
            check.unanswered += 1;
            continue;
        };
        let last = last_answer.entry(edit.server).or_default();
        if edit.answer < *last {
            check.out_of_order += 1;
        }
        *last = (*last).max(edit.answer);
    }
    check
}

/// The sum of `check` over every draft of `tally`.
fn check_drafts(tally: &LoadTally) -> DraftCheck {
    let mut total = DraftCheck::default();
    for (index, stored) in tally.stored_keys.iter().enumerate() {
        let saved: Vec<&SavedEdit> = tally
            .authors
            .iter()
            .filter(|author| author.draft == index)
            .flat_map(|author| author.saved.iter())
            .collect();
        let check = check_draft(stored, &saved);
        total.lost += check.lost;
        total.twice += check.twice;
        total.out_of_order += check.out_of_order;
        total.unanswered += check.unanswered;
    }
    total
}

/// The sum of `count` over the authors of `tally`.
fn sum(tally: &LoadTally, count: impl Fn(&AuthorTally) -> u64) -> u64 {
    tally.authors.iter().map(count).sum()
}

/// The length of `items`, as a count.
fn count_of<T>(items: &[T]) -> u64 {
    u64::try_from(items.len()).unwrap_or(u64::MAX)
}

/// The 95th percentile of every save of `tally`, by nearest rank; zero without a save.
fn save_percentile(tally: &LoadTally) -> Duration {
    let mut times: Vec<Duration> = tally
        .authors
        .iter()
        .flat_map(|author| author.save_times.iter().copied())
        .collect();
    times.sort();
    let rank = (times.len() * 95).div_ceil(100);
    rank.checked_sub(1)
        .and_then(|index| times.get(index).copied())
        .unwrap_or_default()
}

/// The failures of the store met by the authors of `tally`, with their codes in order.
fn store_failures(tally: &LoadTally) -> Option<String> {
    let codes: BTreeSet<&str> = tally
        .authors
        .iter()
        .flat_map(|author| author.failures.iter())
        .chain(tally.failures.iter())
        .map(String::as_str)
        .collect();
    let failed = sum(tally, |author| count_of(&author.failures)) + count_of(&tally.failures);
    (failed > 0).then(|| {
        let codes: Vec<&str> = codes.into_iter().collect();
        format!(
            "no failure of the store: {failed} failed ({})",
            codes.join(", ")
        )
    })
}

/// Each "must be" of STO-12.3 that did not hold in `tally`, with its measured value.
fn failed_musts(tally: &LoadTally, percentile: Duration) -> Vec<String> {
    let drafts = check_drafts(tally);
    let own_conflicts = sum(
        tally,
        |author| if author.shared { 0 } else { author.conflicts },
    );
    let after_lost = sum(tally, |author| author.conflicts_after_lost);
    let checks = [
        (drafts.lost, format!("no edit lost: {} lost", drafts.lost)),
        (
            drafts.twice,
            format!("none applied twice: {} applied twice", drafts.twice),
        ),
        (
            drafts.out_of_order,
            format!(
                "every edit in the order it was answered on its server: {} out of order",
                drafts.out_of_order
            ),
        ),
        (
            drafts.unanswered,
            format!(
                "no edit not answered saved in a draft: {} found",
                drafts.unanswered
            ),
        ),
        (
            own_conflicts,
            format!("conflict only on the shared draft: {own_conflicts} on authors 1 to 45"),
        ),
        (
            after_lost,
            format!("conflict never from a lost answer: {after_lost} after a lost answer"),
        ),
        (
            u64::from(percentile >= SAVE_BOUND),
            format!(
                "saving under 200 ms at the 95th percentile: {} ms",
                percentile.as_millis()
            ),
        ),
    ];
    let mut failures: Vec<String> = checks
        .into_iter()
        .filter_map(|(found, text)| (found > 0).then_some(text))
        .collect();
    failures.extend(store_failures(tally));
    failures
}

/// The verdict of STO-12.3: every "must be" that did not hold, with its value, and the line
/// of what was measured.
pub(crate) fn verdict_of_saves(tally: &LoadTally) -> Row {
    let percentile = save_percentile(tally);
    let measured = format!(
        "STO-12.3 measured: {} saves, {} conflicts, {} lost answers, p95 {} ms",
        sum(tally, |author| count_of(&author.saved)),
        sum(tally, |author| author.conflicts),
        sum(tally, |author| author.requests.lost_answers),
        percentile.as_millis(),
    );
    Row {
        id: "STO-12.3",
        failures: failed_musts(tally, percentile),
        measured,
        details: Vec::new(),
    }
}

/// `requests` over `saved` in hundredths, rounded to the nearest; `None` without a save.
fn hundredths(requests: u64, saved: u64) -> Option<u64> {
    (saved > 0).then(|| (requests * 100 + saved / 2) / saved)
}

/// The ratio of `value` hundredths, as `1.20`.
fn ratio_text(value: u64) -> String {
    format!("{}.{:02}", value / 100, value % 100)
}

/// The line of the requests of `author` per hour (STO-12.4).
fn author_line(author: &AuthorTally) -> String {
    let requests = &author.requests;
    format!(
        "STO-12.4 author {} per hour: {} create, {} read, {} list, {} delete; \
         {} bytes sent, {} bytes received",
        author.number,
        requests.creates * RUNS_PER_HOUR,
        requests.reads * RUNS_PER_HOUR,
        requests.lists * RUNS_PER_HOUR,
        requests.deletes * RUNS_PER_HOUR,
        requests.bytes_sent * RUNS_PER_HOUR,
        requests.bytes_received * RUNS_PER_HOUR,
    )
}

/// The requests and the saved edits of the authors of `tally` that `counts`.
fn requests_of(tally: &LoadTally, counts: impl Fn(&AuthorTally) -> bool) -> (u64, u64) {
    let requests = sum(tally, |author| {
        if counts(author) {
            author.requests.total()
        } else {
            0
        }
    });
    let saved = sum(tally, |author| {
        if counts(author) {
            count_of(&author.saved)
        } else {
            0
        }
    });
    (requests, saved)
}

/// The verdict of STO-12.4: at most 1.2 requests of every kind per edit answered saved for the
/// authors alone on their draft; the requests per saved edit of the shared draft and the bytes
/// of all reported, and the requests of each author per hour.
pub(crate) fn verdict_of_requests(tally: &LoadTally) -> Row {
    let (requests, saved) = requests_of(tally, |_| true);
    let (alone_requests, alone_saved) = requests_of(tally, |author| !author.shared);
    let (shared_requests, shared_saved) = requests_of(tally, |author| author.shared);
    let sent = sum(tally, |author| author.requests.bytes_sent);
    let received = sum(tally, |author| author.requests.bytes_received);
    let alone = hundredths(alone_requests, alone_saved);
    let must = "at most 1.2 requests per saved edit for the authors alone on their draft";
    let failures = match alone {
        None => vec![format!("{must}: no edit saved")],
        Some(_) if alone_requests * 10 <= alone_saved * 12 => Vec::new(),
        Some(value) => vec![format!("{must}: {}", ratio_text(value))],
    };
    let text = |ratio: Option<u64>| ratio.map_or_else(|| "no".to_owned(), ratio_text);
    let measured = format!(
        "STO-12.4 measured: {requests} requests, {saved} saved edits, {} per saved edit alone \
         on a draft, {} per saved edit on the shared draft, {sent} bytes sent, {received} bytes \
         received",
        text(alone),
        text(hundredths(shared_requests, shared_saved)),
    );
    Row {
        id: "STO-12.4",
        failures,
        measured,
        details: tally.authors.iter().map(author_line).collect(),
    }
}
