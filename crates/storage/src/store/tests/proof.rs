//! The proof of a store (STO-4.2, STO-4.15, STO-4.16).

use std::sync::Mutex;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use uuid::Uuid;

use super::{TestFolder, code_and_wait, open};
use crate::store::{
    CreateOutcome, FolderUse, ObjectName, ObjectStore, ReadOutcome, StoreFuture, prove_store,
};

/// 2026-12-10T09:00:00Z.
const START: i128 = 1_796_893_200_000_000_000;

/// The way a test store departs from a good one.
#[derive(Clone, Copy)]
enum Fault {
    /// The second create answers `Created`.
    SecondCreateCreated,
    /// The read of the name never written answers `Found`.
    AbsentReadFound,
    /// The read of the proof object gives other bytes.
    OtherBytes,
    /// The first create fails with `CYX_STO_UNAVAILABLE`.
    FirstCreateFails,
    /// No create has a clear answer.
    CreatesUnclear,
    /// The first create is made, the second has no clear answer.
    SecondCreateUnclear,
}

/// A store in memory of one object, with one fault.
struct FaultyStore {
    /// Its fault.
    fault: Fault,
    /// The body of the first create, once made.
    body: Mutex<Option<Vec<u8>>>,
}

impl ObjectStore for FaultyStore {
    fn create<'a>(&'a self, _: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut stored = self.body.lock().unwrap();
            match (self.fault, stored.is_some()) {
                (Fault::FirstCreateFails, _) => Err(Failure::retry_after(
                    RetryAfterErrorCode::STO_UNAVAILABLE,
                    RetryAfterSeconds::new(5).unwrap(),
                )),
                (Fault::CreatesUnclear, _) | (Fault::SecondCreateUnclear, true) => {
                    Ok(CreateOutcome::Unclear)
                }
                (Fault::SecondCreateCreated, _) | (_, false) => {
                    *stored = Some(body);
                    Ok(CreateOutcome::Created)
                }
                (_, true) => Ok(CreateOutcome::Exists),
            }
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            let stored = self.body.lock().unwrap().clone().unwrap();
            let absent = name.as_str().ends_with("-absent");
            Ok(match (self.fault, absent) {
                (Fault::AbsentReadFound, true) => ReadOutcome::Found(stored),
                (_, true) => ReadOutcome::Absent,
                (Fault::OtherBytes, false) => ReadOutcome::Found(vec![0; 16]),
                (_, false) => ReadOutcome::Found(stored),
            })
        })
    }

    fn list<'a>(&'a self, _: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn delete<'a>(&'a self, _: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async { Ok(()) })
    }
}

/// The proof on `store`, with a manual clock and 10 scripted bytes.
async fn prove(store: &dyn ObjectStore) -> Result<(), Failure> {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START));
    let randomness = ScriptedRandomness::new((1..=10).collect());
    prove_store(store, &clock, &randomness).await
}

#[tokio::test]
async fn sto_4_2_sto_4_15_a_folder_passes_the_proof_and_keeps_its_object() {
    let folder = TestFolder::new(17);
    let store = open(folder.path(), FolderUse::Command);
    prove(&store).await.unwrap();
    let names = store.list("").await.unwrap();
    assert_eq!(names.len(), 1);
    let hexadecimal = names[0].as_str().strip_prefix("proof/").unwrap();
    assert_eq!(hexadecimal, "01a25f2e4e807102830405060708090a");
    let read = store.read(&names[0], 16).await.unwrap();
    let ReadOutcome::Found(body) = read else {
        panic!("the proof object is absent");
    };
    let written = Uuid::from_slice(&body).unwrap().simple().to_string();
    assert_eq!(written, hexadecimal);
}

#[tokio::test]
async fn sto_4_2_sto_4_16_a_store_that_answers_wrongly_is_not_supported() {
    for fault in [
        Fault::SecondCreateCreated,
        Fault::AbsentReadFound,
        Fault::OtherBytes,
    ] {
        let store = FaultyStore {
            fault,
            body: Mutex::new(None),
        };
        let failure = prove(&store).await.unwrap_err();
        assert_eq!(code_and_wait(&failure), ("CYX_STO_NOT_SUPPORTED", Some(60)));
    }
}

#[tokio::test]
async fn sto_4_2_a_failed_operation_gives_its_own_failure() {
    let store = FaultyStore {
        fault: Fault::FirstCreateFails,
        body: Mutex::new(None),
    };
    let failure = prove(&store).await.unwrap_err();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
}

#[tokio::test]
async fn sto_4_2_sto_4_12_test_case_6a_a_store_without_a_clear_answer_is_unavailable() {
    for fault in [Fault::CreatesUnclear, Fault::SecondCreateUnclear] {
        let store = FaultyStore {
            fault,
            body: Mutex::new(None),
        };
        let failure = prove(&store).await.unwrap_err();
        assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    }
}
