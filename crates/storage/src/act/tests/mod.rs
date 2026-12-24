//! The tests of the order of an act (STO-3.14 to STO-3.16, STO-9.8), with the fake store of the
//! sequences.

mod tries;

use std::sync::Mutex;
use std::time::Duration;

use ceyx_clock_and_randomness::ManualClock;
use ceyx_contracts::generated::{EndReason, StepBody};

use super::{ActOutcome, ActPlan, ActState, StepContent, run_act};
use crate::feed::Outcome;
use crate::removal::tests::ports::{
    Ports, Witness, Witnessed, YieldingStore, code, published, put, raw_body, sequence, steps_of,
    tree_of,
};
use crate::removal::{SequenceState, end_body, read_sequence};
use crate::sequence::tests::fake_store::{FakeStore, ScriptedCreate};
use crate::sequence::{SequenceName, StepHolding, StepNumber, StepPlace};
use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture, unavailable};

/// An act that writes `body` as the next state of `sequence`, its content taking `slow` seconds
/// of `clock` on each of its first starts.
struct StatePlan<'a> {
    /// The sequence.
    sequence: SequenceName,
    /// The body of its step.
    body: StepBody,
    /// The clock of its server.
    clock: &'a ManualClock,
    /// The seconds the content takes, one entry per start; none once they are used.
    slow: Mutex<Vec<u64>>,
    /// What the witness had been asked when the content was written, at each start.
    seen: Mutex<Vec<usize>>,
    /// The witness of the act.
    witness: &'a Witness<'a>,
}

impl<'a> StatePlan<'a> {
    /// The act on `sequence` of the server of `clock`, witnessed by `witness`.
    fn new(sequence: &str, clock: &'a ManualClock, witness: &'a Witness<'a>) -> Self {
        Self {
            sequence: crate::removal::tests::ports::sequence(sequence),
            body: raw_body(
                "ceyx.grants",
                tree_of(&published("examples", "ceyx.grants")[0]),
            ),
            clock,
            slow: Mutex::new(Vec::new()),
            seen: Mutex::new(Vec::new()),
            witness,
        }
    }
}

impl ActPlan for StatePlan<'_> {
    type Checked = ();

    fn read_and_check<'a>(&'a self, store: &'a dyn ObjectStore) -> StoreFuture<'a, ActState<()>> {
        Box::pin(async move {
            Ok(match read_sequence(store, &self.sequence).await? {
                SequenceState::Gone { .. } => ActState::Gone,
                SequenceState::Open { last, .. } => ActState::On {
                    after: last,
                    checked: (),
                },
            })
        })
    }

    fn write_content<'a>(
        &'a self,
        _store: &'a dyn ObjectStore,
        _checked: &'a (),
    ) -> StoreFuture<'a, StepContent> {
        Box::pin(async move {
            self.seen.lock().unwrap().push(self.witness.asked().len());
            let slow = self.slow.lock().unwrap().pop();
            if let Some(seconds) = slow {
                self.clock.advance(Duration::from_secs(seconds));
            }
            Ok(StepContent {
                holding: StepHolding::State(self.body.clone()),
                claim: None,
            })
        })
    }
}

/// A store whose creates take `seconds` of `clock` each.
struct SlowStore<'a> {
    /// The store.
    store: &'a FakeStore,
    /// The clock of the server.
    clock: &'a ManualClock,
    /// The seconds of each create.
    seconds: u64,
}

impl ObjectStore for SlowStore<'_> {
    fn create<'b>(&'b self, name: &'b ObjectName, body: Vec<u8>) -> StoreFuture<'b, CreateOutcome> {
        self.clock.advance(Duration::from_secs(self.seconds));
        self.store.create(name, body)
    }

    fn read<'b>(
        &'b self,
        name: &'b ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'b, ReadOutcome> {
        self.store.read(name, maximum_bytes)
    }

    fn list<'b>(&'b self, prefix: &'b str) -> StoreFuture<'b, Vec<ObjectName>> {
        self.store.list(prefix)
    }

    fn delete<'b>(&'b self, name: &'b ObjectName) -> StoreFuture<'b, ()> {
        self.store.delete(name)
    }
}

/// The place of step `number` of `name`.
fn place(name: &str, number: u64) -> StepPlace {
    StepPlace {
        sequence: sequence(name),
        number: StepNumber::new(number).unwrap(),
    }
}

#[tokio::test]
async fn sto_3_15_an_act_announces_then_writes_its_content_then_its_step_then_done() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let witness = Witness::new(&ports.clock, 0);
    let plan = StatePlan::new("grants/f_sales", &ports.clock, &witness);
    let outcome = run_act(&ports.writer(&store), &plan.sequence, &plan, &witness)
        .await
        .unwrap();
    let ActOutcome::Written(step) = outcome else {
        panic!("the act was not written");
    };
    assert_eq!(step.document().record_id.as_deref(), Some("record-1"));
    assert_eq!(*plan.seen.lock().unwrap(), vec![1]);
    let written = place("grants/f_sales", 1);
    assert_eq!(
        witness.asked(),
        vec![
            Witnessed::Announced(written.clone()),
            Witnessed::Done(written, Outcome::Done)
        ]
    );
}

#[tokio::test]
async fn sto_3_16_an_act_whose_create_comes_after_10_seconds_is_abandoned_tried_once_more_then_unavailable()
 {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let witness = Witness::new(&ports.clock, 11);
    let plan = StatePlan::new("grants/f_sales", &ports.clock, &witness);
    let failure = run_act(&ports.writer(&store), &plan.sequence, &plan, &witness)
        .await
        .unwrap_err();
    assert_eq!(code(&failure), code(&unavailable()));
    let first = place("grants/f_sales", 1);
    assert_eq!(
        witness.asked(),
        vec![
            Witnessed::Announced(first.clone()),
            Witnessed::Done(first.clone(), Outcome::Abandoned),
            Witnessed::Announced(first.clone()),
            Witnessed::Done(first, Outcome::Abandoned),
        ]
    );
    assert!(store.names().is_empty());
}

#[tokio::test]
async fn sto_3_16_an_act_abandoned_once_is_done_on_its_second_start() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let witness = Witness::new(&ports.clock, 0);
    let plan = StatePlan::new("grants/f_sales", &ports.clock, &witness);
    plan.slow.lock().unwrap().push(11);
    let outcome = run_act(&ports.writer(&store), &plan.sequence, &plan, &witness)
        .await
        .unwrap();
    assert!(matches!(outcome, ActOutcome::Written(_)));
    let asked = witness.asked();
    assert_eq!(asked.len(), 4);
    assert_eq!(
        asked[1],
        Witnessed::Done(place("grants/f_sales", 1), Outcome::Abandoned)
    );
    assert_eq!(
        asked[3],
        Witnessed::Done(place("grants/f_sales", 1), Outcome::Done)
    );
}

#[tokio::test]
async fn sto_3_16_a_repeat_of_the_create_after_10_seconds_is_not_sent() {
    let store = FakeStore::default();
    store.script(&[
        ScriptedCreate::UnclearWithoutWrite,
        ScriptedCreate::UnclearWithoutWrite,
    ]);
    let ports = Ports::new(1);
    let slow = SlowStore {
        store: &store,
        clock: &ports.clock,
        seconds: 11,
    };
    let witness = Witness::new(&ports.clock, 0);
    let plan = StatePlan::new("grants/f_sales", &ports.clock, &witness);
    let failure = run_act(&ports.writer(&slow), &plan.sequence, &plan, &witness)
        .await
        .unwrap_err();
    assert_eq!(code(&failure), code(&unavailable()));
    assert_eq!(store.take_sent().len(), 2);
    assert!(store.names().is_empty());
}

#[tokio::test]
async fn sto_3_14_one_state_of_an_entry_and_of_the_grants_of_a_folder_after_another() {
    for name in ["entries/d_a", "grants/f_sales"] {
        let store = FakeStore::default();
        let shared = YieldingStore(&store);
        let (first, second) = (Ports::new(1), Ports::new(2));
        let (witness_one, witness_two) = (
            Witness::new(&first.clock, 0),
            Witness::new(&second.clock, 0),
        );
        let (plan_one, plan_two) = (
            StatePlan::new(name, &first.clock, &witness_one),
            StatePlan::new(name, &second.clock, &witness_two),
        );
        let (writer_one, writer_two) = (first.writer(&shared), second.writer(&shared));
        let (one, two) = tokio::join!(
            run_act(&writer_one, &plan_one.sequence, &plan_one, &witness_one),
            run_act(&writer_two, &plan_two.sequence, &plan_two, &witness_two),
        );
        let outcomes = [one.unwrap(), two.unwrap()];
        assert_eq!(
            outcomes
                .iter()
                .filter(|outcome| matches!(outcome, ActOutcome::Written(_)))
                .count(),
            1,
            "{name}"
        );
        assert_eq!(
            outcomes
                .iter()
                .filter(|outcome| matches!(outcome, ActOutcome::Taken(_)))
                .count(),
            1,
            "{name}"
        );
        assert_eq!(steps_of(&store, &sequence(name)).await.len(), 1);
        let lost = if matches!(outcomes[0], ActOutcome::Taken(_)) {
            &witness_one
        } else {
            &witness_two
        };
        assert_eq!(
            lost.asked()[1],
            Witnessed::Done(place(name, 1), Outcome::Abandoned)
        );
    }
}

#[tokio::test]
async fn sto_9_8_con_61_3_an_act_on_removed_grants_answers_gone_and_writes_nothing() {
    let store = FakeStore::default();
    let grants = sequence("grants/f_sales");
    put(
        &store,
        &grants,
        None,
        StepHolding::State(end_body(EndReason::Removed).unwrap()),
    )
    .await;
    let ports = Ports::new(1);
    let witness = Witness::new(&ports.clock, 0);
    let plan = StatePlan::new("grants/f_sales", &ports.clock, &witness);
    let outcome = run_act(&ports.writer(&store), &grants, &plan, &witness)
        .await
        .unwrap();
    assert_eq!(outcome, ActOutcome::Gone);
    assert!(witness.asked().is_empty());
    assert_eq!(steps_of(&store, &grants).await.len(), 1);
}

/// An act that read its sequence before a removal: it writes the first step of `grants/f_sales`
/// whatever the sequence holds now.
struct Stale<'a>(&'a StatePlan<'a>);

impl ActPlan for Stale<'_> {
    type Checked = ();

    fn read_and_check<'a>(&'a self, _store: &'a dyn ObjectStore) -> StoreFuture<'a, ActState<()>> {
        Box::pin(async {
            Ok(ActState::On {
                after: None,
                checked: (),
            })
        })
    }

    fn write_content<'a>(
        &'a self,
        store: &'a dyn ObjectStore,
        checked: &'a (),
    ) -> StoreFuture<'a, StepContent> {
        self.0.write_content(store, checked)
    }
}

#[tokio::test]
async fn sto_9_8_an_act_whose_step_a_removal_took_answers_gone() {
    let store = FakeStore::default();
    let grants = sequence("grants/f_sales");
    let ports = Ports::new(1);
    let witness = Witness::new(&ports.clock, 0);
    let plan = StatePlan::new("grants/f_sales", &ports.clock, &witness);
    let removed = StepHolding::State(end_body(EndReason::Removed).unwrap());
    put(&store, &grants, None, removed).await;
    let outcome = run_act(&ports.writer(&store), &grants, &Stale(&plan), &witness)
        .await
        .unwrap();
    assert_eq!(outcome, ActOutcome::Gone);
    let first = place("grants/f_sales", 1);
    assert_eq!(
        witness.asked()[1],
        Witnessed::Done(first, Outcome::Abandoned)
    );
    assert_eq!(steps_of(&store, &grants).await.len(), 1);
}

#[tokio::test]
async fn sto_3_15_every_failure_of_the_store_during_an_act_is_answered() {
    let store = FakeStore::default();
    let grants = sequence("grants/f_sales");
    put(
        &store,
        &grants,
        None,
        StepHolding::State(raw_body(
            "ceyx.grants",
            tree_of(&published("examples", "ceyx.grants")[0]),
        )),
    )
    .await;
    let ports = Ports::new(1);
    let witness = Witness::new(&ports.clock, 0);
    let plan = StatePlan::new("grants/f_sales", &ports.clock, &witness);
    let act =
        async |cut: &dyn ObjectStore| run_act(&ports.writer(cut), &grants, &plan, &witness).await;
    assert!(crate::removal::tests::ports::every_cut(&store, act).await > 2);
}
