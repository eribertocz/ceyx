//! The read-only mode of a server (ADM-6.6, ADM-6.7, STO-11.3, STO-4.16).

use std::sync::{Arc, Mutex};

use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};

use super::{code_and_wait, name};
use crate::store::{
    CreateOutcome, GuardedStore, Mode, ObjectName, ObjectStore, ProofFuture, ReadOnlyReason,
    ReadOutcome, StoreFuture, StoreProof, StoreProved, is_read_only,
};

/// A store in memory that answers every operation and records which ones reached it.
#[derive(Default)]
struct RecordingStore {
    /// The operations that reached it, in order.
    reached: Mutex<Vec<&'static str>>,
}

impl RecordingStore {
    /// Records that `operation` reached the store.
    fn record(&self, operation: &'static str) {
        self.reached.lock().unwrap().push(operation);
    }

    /// The operations that reached the store, in order.
    fn reached(&self) -> Vec<&'static str> {
        self.reached.lock().unwrap().clone()
    }
}

impl ObjectStore for RecordingStore {
    fn create<'a>(&'a self, _: &'a ObjectName, _: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        self.record("create");
        Box::pin(async { Ok(CreateOutcome::Created) })
    }

    fn read<'a>(&'a self, _: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        self.record("read");
        Box::pin(async { Ok(ReadOutcome::Absent) })
    }

    fn list<'a>(&'a self, _: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.record("list");
        Box::pin(async { Ok(Vec::new()) })
    }

    fn delete<'a>(&'a self, _: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.record("delete");
        Box::pin(async { Ok(()) })
    }
}

/// A proof that gives one scripted answer.
struct ScriptedProof(Result<(), Failure>);

impl StoreProof for ScriptedProof {
    fn prove(&self) -> ProofFuture<'_> {
        let proved = StoreProved::undecided_clock(self.0);
        Box::pin(async move { proved })
    }
}

/// A proof that passes.
const PASSES: ScriptedProof = ScriptedProof(Ok(()));

/// A proof that fails with `code` and a wait of `seconds`.
fn fails(code: RetryAfterErrorCode, seconds: u32) -> ScriptedProof {
    ScriptedProof(Err(Failure::retry_after(
        code,
        RetryAfterSeconds::new(seconds).unwrap(),
    )))
}

/// A proof that answers `CYX_STO_NOT_SUPPORTED`.
fn not_supported() -> ScriptedProof {
    fails(RetryAfterErrorCode::STO_NOT_SUPPORTED, 60)
}

/// A proof that answers `CYX_STO_CLOCK_SKEW`.
fn clock_skew() -> ScriptedProof {
    fails(RetryAfterErrorCode::STO_CLOCK_SKEW, 60)
}

/// A proof that answers `CYX_STO_UNAVAILABLE`.
fn unavailable() -> ScriptedProof {
    fails(RetryAfterErrorCode::STO_UNAVAILABLE, 5)
}

/// A new guard over a new recording store.
fn guard() -> (Arc<RecordingStore>, GuardedStore) {
    let inner = Arc::new(RecordingStore::default());
    let guarded = GuardedStore::new(inner.clone());
    (inner, guarded)
}

/// Runs the four operations on `guarded` and gives the answers of `create` and `delete`.
async fn every_operation(
    guarded: &GuardedStore,
) -> (Result<CreateOutcome, Failure>, Result<(), Failure>) {
    let object = name("dashboards/one");
    let created = guarded.create(&object, b"body".to_vec()).await;
    guarded.read(&object, 16).await.unwrap();
    guarded.list("dashboards/").await.unwrap();
    let deleted = guarded.delete(&object).await;
    (created, deleted)
}

/// Asserts that `guarded` is read-only for `reason`: writes are refused and reach nothing,
/// reads reach `inner`.
async fn assert_read_only(inner: &RecordingStore, guarded: &GuardedStore, reason: ReadOnlyReason) {
    assert_eq!(guarded.mode(), Mode::ReadOnly(reason));
    let (created, deleted) = every_operation(guarded).await;
    assert_eq!(
        code_and_wait(&created.unwrap_err()),
        ("CYX_STO_READ_ONLY", Some(60))
    );
    assert_eq!(
        code_and_wait(&deleted.unwrap_err()),
        ("CYX_STO_READ_ONLY", Some(60))
    );
    assert_eq!(inner.reached(), ["read", "list"]);
}

#[tokio::test]
async fn adm_6_6_a_writable_guard_sends_every_operation_to_the_store() {
    let (inner, guarded) = guard();
    assert_eq!(guarded.mode(), Mode::Writable);
    let (created, deleted) = every_operation(&guarded).await;
    assert_eq!(created.unwrap(), CreateOutcome::Created);
    deleted.unwrap();
    assert_eq!(inner.reached(), ["create", "read", "list", "delete"]);
}

#[tokio::test]
async fn adm_6_6_sto_11_3_a_store_not_supported_makes_the_server_read_only() {
    let (inner, guarded) = guard();
    let failure = guarded.prove(&not_supported()).await.outcome.unwrap_err();
    assert_eq!(failure.code_text(), "CYX_STO_NOT_SUPPORTED");
    assert_read_only(&inner, &guarded, ReadOnlyReason::NotSupported).await;
    assert_eq!(
        ReadOnlyReason::NotSupported.code(),
        RetryAfterErrorCode::STO_NOT_SUPPORTED
    );
}

#[tokio::test]
async fn adm_6_6_sto_11_3_a_wrong_clock_makes_the_server_read_only() {
    let (inner, guarded) = guard();
    let failure = guarded.prove(&clock_skew()).await.outcome.unwrap_err();
    assert_eq!(failure.code_text(), "CYX_STO_CLOCK_SKEW");
    assert_read_only(&inner, &guarded, ReadOnlyReason::ClockSkew).await;
    assert_eq!(
        ReadOnlyReason::ClockSkew.code(),
        RetryAfterErrorCode::STO_CLOCK_SKEW
    );
}

#[tokio::test]
async fn adm_6_6_a_proof_that_passes_leaves_the_mode() {
    let (inner, guarded) = guard();
    guarded.prove(&clock_skew()).await.outcome.unwrap_err();
    guarded.prove(&PASSES).await.outcome.unwrap();
    assert_eq!(guarded.mode(), Mode::Writable);
    let created = guarded.create(&name("dashboards/one"), Vec::new()).await;
    assert_eq!(created.unwrap(), CreateOutcome::Created);
    assert_eq!(inner.reached(), ["create"]);
}

#[tokio::test]
async fn adm_6_7_an_unreachable_store_does_not_make_the_server_read_only() {
    let (_, guarded) = guard();
    let failure = guarded.prove(&unavailable()).await.outcome.unwrap_err();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    assert_eq!(guarded.mode(), Mode::Writable);
}

#[tokio::test]
async fn adm_6_7_an_unreachable_store_keeps_the_first_reason() {
    let (_, guarded) = guard();
    guarded.prove(&not_supported()).await.outcome.unwrap_err();
    guarded.prove(&unavailable()).await.outcome.unwrap_err();
    assert_eq!(guarded.mode(), Mode::ReadOnly(ReadOnlyReason::NotSupported));
}

#[tokio::test]
async fn adm_6_6_a_corrupt_proof_leaves_the_mode_unchanged() {
    let (_, guarded) = guard();
    let corrupt = ScriptedProof(Err(Failure::new(ErrorCode::STO_CORRUPT)));
    guarded.prove(&corrupt).await.outcome.unwrap_err();
    assert_eq!(guarded.mode(), Mode::Writable);
    guarded.prove(&clock_skew()).await.outcome.unwrap_err();
    let failure = guarded.prove(&corrupt).await.outcome.unwrap_err();
    assert_eq!(failure.code_text(), "CYX_STO_CORRUPT");
    assert_eq!(guarded.mode(), Mode::ReadOnly(ReadOnlyReason::ClockSkew));
}

#[tokio::test]
async fn sto_4_16_the_read_only_answer_waits_60_seconds() {
    let (_, guarded) = guard();
    guarded.prove(&not_supported()).await.outcome.unwrap_err();
    let failure = guarded.delete(&name("dashboards/one")).await.unwrap_err();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_READ_ONLY", Some(60)));
    assert!(is_read_only(&failure));
    assert!(!is_read_only(&Failure::new(ErrorCode::STO_CORRUPT)));
}
