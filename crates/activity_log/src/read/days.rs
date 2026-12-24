//! The days a page of the log reads (STO-8.2). The first page of a reader lists the whole log
//! once. The pages after it list only the days not joined yet: a joined day receives no record
//! any more, and it goes only whole, the oldest first (STO-8.5, STO-9.7), so reading whether the
//! oldest one is still there says whether cleaning removed any.

use std::collections::{BTreeMap, BTreeSet};

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid;
use ceyx_storage::sequence::StepNumber;
use ceyx_storage::store::{ObjectStore, ReadOutcome};
use ceyx_storage::tree::{ReadFuture, Several};

use super::kept::KeptSteps;
use crate::chain::failures::is_corrupt;
use crate::chain::records::Day;
use crate::day::joined_sequence;

/// The most days not joined that a page lists one by one: with more, it lists the whole log.
const MOST_OPEN: usize = 8;

/// How far from the clock of this server the clock of another one may be, in nanoseconds: one
/// minute, above the bound of STO-4.5.
const CLOCKS_APART: i128 = 60_000_000_000;

/// The nanoseconds of a day.
const DAY: i128 = 86_400_000_000_000;

/// The most bytes read to know whether a joined day is still there: 1 MB (CON-57.3).
const MOST_JOINED_BYTES: u64 = 1_000_000;

/// The chains of a day as the list of the log names them: the highest step listed of each, by
/// its server.
pub(super) type ListedChains = BTreeMap<String, u64>;

/// The days to read, in order, each with its chains; those of a day known to be joined are not
/// listed.
pub(super) type Days = BTreeMap<Day, ListedChains>;

/// The days of the log a reader knows.
#[derive(Clone, Default)]
pub(super) struct KnownDays {
    /// The days whose joined day was listed.
    joined: BTreeSet<Day>,
    /// The days not joined to list again: those with a chain, and those a record may still arrive on.
    open: BTreeSet<Day>,
    /// The last day looked at: the ones after it are not known.
    last: Option<Day>,
}

/// What a list says of one day.
#[derive(Default)]
struct ListedDay {
    /// Its chains.
    chains: ListedChains,
    /// Whether its joined day is there.
    is_joined: bool,
}

/// The first and the last day a record may still arrive on at `now`, whatever the clock of its
/// server (STO-4.5). The day of a record is chosen before it is stored, and a slow store may take
/// it long after midnight: a day is waited for one whole day more.
fn written_on(now: WallTime) -> Result<(Day, Day), Failure> {
    let day_at = |apart: i128| {
        let instant = WallTime::from_unix_nanoseconds(now.unix_nanoseconds() + apart);
        let text = instant.rfc3339()?;
        Day::parse(text.get(..10)?)
    };
    let days = day_at(-DAY - CLOCKS_APART).zip(day_at(CLOCKS_APART));
    days.ok_or_else(Failure::internal)
}

/// Every day the log holds a chain or a joined day of, as the days `kept` knows and the clock
/// `now` tell; the days found are kept for the pages after.
///
/// # Errors
///
/// The failure of the store.
pub(super) async fn days_of(
    store: &dyn ObjectStore,
    kept: &KeptSteps,
    now: WallTime,
) -> Result<Days, Failure> {
    let (first, last) = written_on(now)?;
    let mut known = kept.days()?;
    let mut day = known.last.clone();
    while let Some(next) = day.as_ref().and_then(Day::next)
        && next <= last
        && known.open.len() <= MOST_OPEN
    {
        known.open.insert(next.clone());
        day = Some(next);
    }
    if day.is_none() || known.open.len() > MOST_OPEN {
        return whole_log(store, kept, (first, last)).await;
    }
    known.last = day;
    let mut days = open_days(store, &mut known, &first).await?;
    forget_removed(store, kept, &mut known).await?;
    let unlisted = known
        .joined
        .iter()
        .map(|day| (day.clone(), BTreeMap::new()));
    days.extend(unlisted);
    kept.keep_days(known)?;
    Ok(days)
}

/// Every day of the log, by one list of all of it; a record may still arrive on the days `first`
/// to `last`.
async fn whole_log(
    store: &dyn ObjectStore,
    kept: &KeptSteps,
    (first, last): (Day, Day),
) -> Result<Days, Failure> {
    let listed = listed_days(store, "activity/").await?;
    let mut known = KnownDays {
        last: listed.keys().next_back().max(Some(&last)).cloned(),
        open: std::iter::successors(Some(first), Day::next)
            .take_while(|day| *day <= last)
            .collect(),
        ..KnownDays::default()
    };
    let mut days = Days::new();
    for (day, found) in listed {
        if found.is_joined {
            known.open.remove(&day);
            known.joined.insert(day.clone());
        } else {
            known.open.insert(day.clone());
        }
        days.insert(day, found.chains);
    }
    kept.keep_days(known)?;
    Ok(days)
}

/// The open days of `known` that hold something, each listed alone. One found joined is known
/// as such from now on; an empty one before `first`, on which no record arrives any more, is not
/// listed again.
async fn open_days(
    store: &dyn ObjectStore,
    known: &mut KnownDays,
    first: &Day,
) -> Result<Days, Failure> {
    let mut days = Days::new();
    let open = std::mem::take(&mut known.open);
    let lists = open.iter().map(|day| -> ReadFuture<'_, _> {
        Box::pin(async move { listed_days(store, &format!("activity/{}/", day.as_str())).await })
    });
    let mut lists = Several::new(lists);
    for day in &open {
        let mut listed = lists.next().await.ok_or_else(Failure::internal)??;
        let Some(found) = listed.remove(day) else {
            if day >= first {
                known.open.insert(day.clone());
            }
            continue;
        };
        if found.is_joined {
            known.joined.insert(day.clone());
        } else {
            known.open.insert(day.clone());
        }
        days.insert(day.clone(), found.chains);
    }
    Ok(days)
}

/// The days named by the list of `prefix`, in order.
async fn listed_days(
    store: &dyn ObjectStore,
    prefix: &str,
) -> Result<BTreeMap<Day, ListedDay>, Failure> {
    let mut days: BTreeMap<Day, ListedDay> = BTreeMap::new();
    for name in store.list(prefix).await? {
        let mut segments = name.as_str().split('/').skip(1);
        let (Some(day), Some(server)) = (segments.next().and_then(Day::parse), segments.next())
        else {
            continue;
        };
        let found = days.entry(day).or_default();
        found.is_joined |= server == "joined";
        if Uuid::parse(server).is_none() {
            continue;
        }
        let number = segments.nth(1).and_then(|number| number.parse().ok());
        let highest = found.chains.entry(server.to_owned()).or_default();
        *highest = number.unwrap_or(0).max(*highest);
    }
    Ok(days)
}

/// Forgets the joined days cleaning removed, from the oldest one known to the first still there.
async fn forget_removed(
    store: &dyn ObjectStore,
    kept: &KeptSteps,
    known: &mut KnownDays,
) -> Result<(), Failure> {
    while let Some(oldest) = known.joined.first()
        && !is_still_joined(store, oldest).await?
    {
        kept.forget(oldest)?;
        known.joined.pop_first();
    }
    Ok(())
}

/// Whether the joined day of `day` is in the store, damaged or not.
///
/// # Errors
///
/// The failure of the store.
pub(super) async fn is_still_joined(store: &dyn ObjectStore, day: &Day) -> Result<bool, Failure> {
    let name = joined_sequence(day)?.step_object(StepNumber::FIRST)?;
    match store.read(&name, MOST_JOINED_BYTES).await {
        Ok(ReadOutcome::Found(_)) => Ok(true),
        Ok(ReadOutcome::Absent) => Ok(false),
        Err(failure) if is_corrupt(&failure) => Ok(true),
        Err(failure) => Err(failure),
    }
}
