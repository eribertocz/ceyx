//! The tests of name claims (STO-3.12, CON-52), with the fake store of the sequences.

use std::collections::BTreeMap;
use std::sync::Mutex;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::{EndReason, StepKind};

use super::{ClaimHolders, ClaimKind, ClaimName, FoldedName, claim_name, release_name};
use crate::removal::end_body;
use crate::removal::tests::ports::{
    Ports, YieldingStore, code, published, put, raw_body, sequence, steps_of, tree_of,
};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{NewStep, StepHolding, StepPlace, WriteOutcome, end_of};
use crate::store::{StoreFuture, corrupt};

/// The claims the items of a test hold.
#[derive(Default)]
struct Holders(Mutex<BTreeMap<String, ClaimName>>);

impl Holders {
    /// `item` now holds `claim`.
    fn hold(&self, item: &str, claim: &ClaimName) {
        self.0
            .lock()
            .unwrap()
            .insert(item.to_owned(), claim.clone());
    }
}

impl ClaimHolders for Holders {
    fn holds<'a>(&'a self, item: &'a Identifier, claim: &'a ClaimName) -> StoreFuture<'a, bool> {
        let held = self.0.lock().unwrap().get(item.as_str()) == Some(claim);
        Box::pin(async move { Ok(held) })
    }
}

/// The identifier `text`.
fn id(text: &str) -> Identifier {
    Identifier::parse(text).unwrap()
}

/// The claim of the dashboard name `folded` in the folder `f_sales`.
fn claim_of(folded: &str) -> ClaimName {
    ClaimName::new(
        &id("f_sales"),
        ClaimKind::Dashboard,
        &FoldedName::new(folded).unwrap(),
    )
    .unwrap()
}

/// Writes the step of `item` that commits `place`, after the item's last step.
async fn commit(store: &FakeStore, item: &str, place: &StepPlace) {
    let ports = Ports::new(60);
    let entries = sequence(&format!("entries/{item}"));
    let last = end_of(store, &entries).await.unwrap();
    let step = NewStep {
        holding: StepHolding::State(raw_body(
            "ceyx.example",
            tree_of(&published("examples", "ceyx.name_claim")[0]),
        )),
        record_id: None,
        claim: Some(place.clone()),
    };
    let written = ports
        .writer(store)
        .write(&entries, last.as_ref(), step)
        .await
        .unwrap();
    assert!(matches!(written, WriteOutcome::Written(_)));
}

#[test]
fn con_52_1_the_claim_of_papa_is_named_by_the_sha256_of_folder_kind_and_folded_name() {
    assert_eq!(
        claim_of("papá").sequence().as_str(),
        "names/49130bb3f01ce58e3810a488ef4899957b61d052168a330201941689acad4cfd"
    );
    assert_eq!(
        claim_of("papa").sequence().as_str(),
        "names/fe7d70ceb90d7f4d2520565f1ca355e92534b5ee029956129e277195d2d583e7"
    );
    let pattern = ClaimName::new(
        &id("f_sales"),
        ClaimKind::Pattern,
        &FoldedName::new("papá").unwrap(),
    )
    .unwrap();
    assert_ne!(pattern, claim_of("papá"));
    assert!(FoldedName::new("").is_none());
}

#[tokio::test]
async fn con_52_2_the_examples_are_read_and_the_test_kit_is_corrupt() {
    for path in published("examples", "ceyx.name_claim") {
        let store = FakeStore::default();
        let claim = claim_of("sales");
        put(
            &store,
            claim.sequence(),
            None,
            StepHolding::State(raw_body("ceyx.name_claim", tree_of(&path))),
        )
        .await;
        let given = claim_name(
            &Ports::new(1).writer(&store),
            &Holders::default(),
            &claim,
            &id("d_other"),
        )
        .await;
        assert!(
            given.is_ok() || code(&given.unwrap_err()) == "CYX_LIB_NAME_TAKEN",
            "{}",
            path.display()
        );
    }
    let kit = published("test-kit", "ceyx.name_claim");
    assert_eq!(kit.len(), 3);
    for path in kit {
        let store = FakeStore::default();
        let claim = claim_of("sales");
        put(
            &store,
            claim.sequence(),
            None,
            StepHolding::State(raw_body("ceyx.name_claim", tree_of(&path))),
        )
        .await;
        let failure = claim_name(
            &Ports::new(1).writer(&store),
            &Holders::default(),
            &claim,
            &id("d_a"),
        )
        .await
        .unwrap_err();
        assert_eq!(failure, corrupt(), "{}", path.display());
    }
}

#[tokio::test]
async fn con_52_3_the_claimed_step_is_named_by_the_commit_and_the_old_name_is_released() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let holders = Holders::default();
    let old = claim_of("sales");
    let place = claim_name(&ports.writer(&store), &holders, &old, &id("d_a"))
        .await
        .unwrap();
    assert_eq!(&place.sequence, old.sequence());
    commit(&store, "d_a", &place).await;
    holders.hold("d_a", &old);
    let new = claim_of("revenue");
    let renamed = claim_name(&ports.writer(&store), &holders, &new, &id("d_a"))
        .await
        .unwrap();
    commit(&store, "d_a", &renamed).await;
    holders.hold("d_a", &new);
    release_name(&ports.writer(&store), &old, &id("d_a"))
        .await
        .unwrap();
    let steps = steps_of(&store, old.sequence()).await;
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[1].document().kind, StepKind::State);
    claim_name(&ports.writer(&store), &holders, &old, &id("d_b"))
        .await
        .unwrap();
    release_name(&ports.writer(&store), &old, &id("d_a"))
        .await
        .unwrap();
    assert_eq!(steps_of(&store, old.sequence()).await.len(), 3);
}

#[tokio::test]
async fn sto_3_12_a_name_held_by_another_item_answers_name_taken() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let holders = Holders::default();
    let claim = claim_of("sales");
    let place = claim_name(&ports.writer(&store), &holders, &claim, &id("d_a"))
        .await
        .unwrap();
    commit(&store, "d_a", &place).await;
    holders.hold("d_a", &claim);
    ports.wait(60);
    let failure = claim_name(&ports.writer(&store), &holders, &claim, &id("d_b"))
        .await
        .unwrap_err();
    assert_eq!(code(&failure), "CYX_LIB_NAME_TAKEN");
    assert_eq!(steps_of(&store, claim.sequence()).await.len(), 1);
}

#[tokio::test]
async fn sto_3_12_a_claim_over_or_of_the_same_item_is_free() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let holders = Holders::default();
    let claim = claim_of("sales");
    claim_name(&ports.writer(&store), &holders, &claim, &id("d_a"))
        .await
        .unwrap();
    let place = claim_name(&ports.writer(&store), &holders, &claim, &id("d_a"))
        .await
        .unwrap();
    commit(&store, "d_a", &place).await;
    let given = claim_name(&ports.writer(&store), &holders, &claim, &id("d_b"))
        .await
        .unwrap();
    assert_eq!(given.number.get(), 3);
    assert!(
        steps_of(&store, &sequence("entries/d_a"))
            .await
            .iter()
            .all(|step| !step.is_void())
    );
}

#[tokio::test]
async fn sto_3_12_a_pending_claim_younger_than_10_seconds_answers_name_taken() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let claim = claim_of("sales");
    claim_name(
        &ports.writer(&store),
        &Holders::default(),
        &claim,
        &id("d_a"),
    )
    .await
    .unwrap();
    ports.wait(9);
    let failure = claim_name(
        &ports.writer(&store),
        &Holders::default(),
        &claim,
        &id("d_b"),
    )
    .await
    .unwrap_err();
    assert_eq!(code(&failure), "CYX_LIB_NAME_TAKEN");
    assert!(steps_of(&store, &sequence("entries/d_a")).await.is_empty());
}

/// Holders whose item commits its claim right after it was read as not held yet.
struct CommittingHolders<'a> {
    /// The store.
    store: &'a FakeStore,
    /// The item and the claim it commits.
    commits: (&'a str, StepPlace),
}

impl ClaimHolders for CommittingHolders<'_> {
    fn holds<'a>(&'a self, _: &'a Identifier, _: &'a ClaimName) -> StoreFuture<'a, bool> {
        Box::pin(async move {
            let (item, place) = &self.commits;
            commit(self.store, item, place).await;
            Ok(false)
        })
    }
}

#[tokio::test]
async fn sto_3_12_a_claim_committed_while_another_item_reads_it_is_not_over() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let claim = claim_of("sales");
    let place = claim_name(
        &ports.writer(&store),
        &Holders::default(),
        &claim,
        &id("d_a"),
    )
    .await
    .unwrap();
    let holders = CommittingHolders {
        store: &store,
        commits: ("d_a", place),
    };

    let failure = claim_name(&ports.writer(&store), &holders, &claim, &id("d_b"))
        .await
        .unwrap_err();

    assert_eq!(code(&failure), "CYX_LIB_NAME_TAKEN");
    assert_eq!(steps_of(&store, claim.sequence()).await.len(), 1);
}

#[tokio::test]
async fn sto_3_12_a_server_that_stopped_between_claim_and_item_step_gives_the_name_after_a_void_step()
 {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let claim = claim_of("sales");
    let stopped = claim_name(
        &ports.writer(&store),
        &Holders::default(),
        &claim,
        &id("d_a"),
    )
    .await
    .unwrap();
    ports.wait(11);
    let given = claim_name(
        &ports.writer(&store),
        &Holders::default(),
        &claim,
        &id("d_b"),
    )
    .await
    .unwrap();
    assert_eq!(given.number.get(), 2);
    let settled = steps_of(&store, &sequence("entries/d_a")).await;
    assert_eq!(settled.len(), 1);
    assert!(settled[0].is_void());
    let settles = settled[0].document().settles.as_ref().unwrap();
    assert_eq!(settles.sequence, stopped.sequence.as_str());
    assert_eq!(settles.number.get(), 1);
}

/// Ends the sequence of `item` with the step `removed` (CON-61.1).
async fn remove(store: &FakeStore, item: &str) {
    let entries = sequence(&format!("entries/{item}"));
    let last = end_of(store, &entries).await.unwrap();
    let removed = StepHolding::State(end_body(EndReason::Removed).unwrap());
    put(store, &entries, last.as_ref(), removed).await;
}

#[tokio::test]
async fn sto_3_12_con_61_1_the_claim_of_an_item_that_is_gone_is_over_and_nothing_follows_its_end() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let holders = Holders::default();
    let claim = claim_of("sales");
    claim_name(&ports.writer(&store), &holders, &claim, &id("d_a"))
        .await
        .unwrap();
    remove(&store, "d_a").await;
    ports.wait(11);
    let given = claim_name(&ports.writer(&store), &holders, &claim, &id("d_b"))
        .await
        .unwrap();
    assert_eq!(given.number.get(), 2);
    assert_eq!(steps_of(&store, &sequence("entries/d_a")).await.len(), 1);
}

/// Holders whose item is removed right after its sequence was read.
struct RemovedHolders<'a>(&'a FakeStore, Mutex<bool>);

impl ClaimHolders for RemovedHolders<'_> {
    fn holds<'a>(&'a self, item: &'a Identifier, _: &'a ClaimName) -> StoreFuture<'a, bool> {
        Box::pin(async move {
            let is_first = !std::mem::replace(&mut *self.1.lock().unwrap(), true);
            if is_first {
                remove(self.0, item.as_str()).await;
            }
            Ok(false)
        })
    }
}

#[tokio::test]
async fn sto_3_12_con_61_1_an_item_removed_while_its_claim_is_settled_gets_no_void_step() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let claim = claim_of("sales");
    let holders = RemovedHolders(&store, Mutex::new(false));
    claim_name(&ports.writer(&store), &holders, &claim, &id("d_a"))
        .await
        .unwrap();
    ports.wait(11);
    claim_name(&ports.writer(&store), &holders, &claim, &id("d_b"))
        .await
        .unwrap();
    assert_eq!(steps_of(&store, &sequence("entries/d_a")).await.len(), 1);
}

#[tokio::test]
async fn sto_3_12_two_servers_create_sales_in_one_folder_at_once_1000_times() {
    for round in 0..1_000_u32 {
        let store = FakeStore::default();
        let shared = YieldingStore(&store);
        let (first, second) = (Ports::new(1), Ports::new(2));
        let holders = Holders::default();
        let claim = claim_of(&format!("sales {round}"));
        let (writer_a, writer_b) = (first.writer(&shared), second.writer(&shared));
        let (item_a, item_b) = (id("d_a"), id("d_b"));
        let (one, two) = tokio::join!(
            claim_name(&writer_a, &holders, &claim, &item_a),
            claim_name(&writer_b, &holders, &claim, &item_b),
        );
        let codes: Vec<&str> = [&one, &two]
            .iter()
            .filter_map(|given| given.as_ref().err().map(code))
            .collect();
        assert_eq!(codes, vec!["CYX_LIB_NAME_TAKEN"], "round {round}");
        assert_eq!(steps_of(&store, claim.sequence()).await.len(), 1);
    }
}

#[tokio::test]
async fn sto_3_12_every_failure_of_the_store_while_a_name_is_claimed_is_answered() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let claim = claim_of("sales");
    claim_name(
        &ports.writer(&store),
        &Holders::default(),
        &claim,
        &id("d_a"),
    )
    .await
    .unwrap();
    commit(
        &store,
        "d_c",
        &StepPlace {
            sequence: sequence("names/other"),
            number: crate::sequence::StepNumber::FIRST,
        },
    )
    .await;
    ports.wait(11);
    let given = async |cut: &dyn crate::store::ObjectStore| {
        claim_name(&ports.writer(cut), &Holders::default(), &claim, &id("d_b")).await
    };
    assert!(crate::removal::tests::ports::every_cut(&store, given).await > 3);
    let released = async |cut: &dyn crate::store::ObjectStore| {
        release_name(&ports.writer(cut), &claim, &id("d_a")).await
    };
    assert!(crate::removal::tests::ports::every_cut(&store, released).await > 1);
    let kept = async |cut: &dyn crate::store::ObjectStore| {
        release_name(&ports.writer(cut), &claim, &id("d_z")).await
    };
    assert!(crate::removal::tests::ports::every_cut(&store, kept).await > 0);
}
