//! Whole nights on the small installation, on a clock that jumps: the right one passes, and each
//! defect planted fails its night, which its seed repeats (PRF-9, test case 4).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, WallTime};

use super::small::{Planted, Small};
use crate::breakage::Breaks;
use crate::ledger::{Item, ItemKind, Shape};
use crate::night::{Ended, run};
use crate::settings::Plan;
use crate::shared::{Company, Shared};
use crate::world::{Act, Change, Outcome};

/// The instant the nights start: 2026-12-23T03:00:00Z.
const START: i128 = 1_797_994_800_000_000_000;

/// How long the night of a test lasts: as the real one.
const LASTS: Duration = Duration::from_hours(1);

/// Runs the night of `seed` with the defect `planted`: how it ended, and what it printed.
fn night(seed: u64, planted: Planted) -> (Ended, Vec<String>) {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START));
    let printed = Mutex::new(Vec::new());
    let ended = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let world = Small::new(Arc::new(clock.clone()), planted);
            let shared = Arc::new(Shared::new(Arc::new(world), Arc::new(clock.clone())));
            let plan = Plan {
                seed,
                lasts: LASTS,
                breaks: Breaks::Everything,
            };
            let print = |line: &str| printed.lock().unwrap().push(line.to_owned());
            let time = async {
                loop {
                    for _ in 0..4 {
                        tokio::task::yield_now().await;
                    }
                    clock.advance(Duration::from_millis(50));
                }
            };
            tokio::select! {
                biased;
                ended = run(&shared, plan, &print) => ended,
                () = time => unreachable!("the time never ends"),
            }
        });
    (ended, printed.into_inner().unwrap())
}

#[test]
fn prf_9_1_prf_9_3_a_night_of_60_minutes_on_a_right_installation_passes() {
    let (ended, printed) = night(1, Planted::Nothing);
    assert_eq!(ended.problems, Vec::<String>::new());
    assert!(ended.breakages > 60, "{}", ended.breakages);
    assert!(printed.len() >= ended.breakages);
}

#[test]
fn prf_9_2_prf_9_3_test_case_4_done_before_it_is_stored_fails_with_a_seed_that_repeats_it() {
    let (first, printed) = night(2, Planted::DoneBeforeStored);
    assert!(
        first
            .problems
            .iter()
            .any(|line| line.contains("is lost") || line.contains("the acts answered left")),
        "{:?}",
        first.problems
    );
    assert_eq!(night(2, Planted::DoneBeforeStored), (first, printed));
}

/// Whether the night of `seed` with the defect `planted` ends with a problem that holds `text`.
fn fails_with(planted: Planted, text: &str) -> bool {
    let (ended, _) = night(3, planted);
    let found = ended.problems.iter().any(|line| line.contains(text));
    assert!(found, "{planted:?}: {:?}", ended.problems);
    found
}

#[test]
fn prf_9_3_the_reader_who_sees_what_was_not_shared_fails_the_night() {
    assert!(fails_with(Planted::ShowsEverything, "showed the reader"));
}

#[test]
fn prf_9_3_two_acts_done_on_one_state_fail_the_night() {
    assert!(fails_with(Planted::NoConflict, "both done, on one state"));
}

#[test]
fn prf_9_3_a_session_honored_after_it_ended_fails_the_night() {
    assert!(fails_with(
        Planted::HonorsEnded,
        "of the session of visitor"
    ));
}

#[test]
fn prf_9_3_a_damaged_object_fails_the_night() {
    assert!(fails_with(Planted::Damaged, "answered \"CYX_STO_CORRUPT\""));
}

/// What is wrong in the refusal of a new name to an item of `kind`, asked alone, because its step
/// was taken each time it was tried.
fn wrong_in_a_step_taken(kind: ItemKind) -> Vec<String> {
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(START)));
    let world = Small::new(Arc::clone(&clock) as _, Planted::Nothing);
    let shared = Shared::new(Arc::new(world), clock);
    let item = Item {
        id: "item".to_owned(),
        identity: "state".to_owned(),
        shape: Shape {
            kind,
            name: "One".to_owned(),
            place: None,
            tags: Vec::new(),
            in_trash: false,
        },
    };
    let act = Act::Change {
        item,
        change: Change::Rename("Other".to_owned()),
    };
    let taken = Outcome::Refused("CYX_STO_CONFLICT".to_owned());
    assert_eq!(shared.note(&act, taken, Company::Alone), None);
    shared.take_problems()
}

#[test]
fn prf_9_3_only_an_act_on_folders_may_lose_its_step_to_another_item() {
    assert_eq!(
        wrong_in_a_step_taken(ItemKind::Folder),
        Vec::<String>::new()
    );
    assert_eq!(wrong_in_a_step_taken(ItemKind::Entry).len(), 1);
}

#[test]
fn prf_9_3_an_act_without_its_record_fails_the_night() {
    assert!(fails_with(Planted::NoRecords, "no record of request"));
}

#[test]
fn prf_9_3_a_server_that_is_not_ready_in_60_seconds_fails_the_night() {
    assert!(fails_with(Planted::NeverReady, "is not ready after 60 s"));
}
