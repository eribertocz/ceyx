//! The tests of acts on the structure of folders run as acts (STO-3.13, STO-3.14, CON-17.9).

use super::super::act::TreeAct;
use super::super::change::TreeChange;
use super::super::read::{folders_sequence, read_tree};
use super::{LEVELS, Lowercase, id, seed, shared};
use crate::act::{ActOutcome, run_act};
use crate::removal::tests::Condemned;
use crate::removal::tests::ports::{Ports, Witness, YieldingStore, steps_of};
use crate::sequence::tests::fake_store::FakeStore;

/// The act that moves the folder `folder` named `name` under `parent`.
fn moving<'a>(folder: &str, name: &str, parent: &str, condemned: &'a Condemned) -> TreeAct<'a> {
    TreeAct {
        changes: vec![TreeChange::Update(shared(folder, name, Some(parent)))],
        forms: &Lowercase,
        condemned,
        levels: LEVELS,
    }
}

/// How many of `outcomes` are `Written`, and how many `Taken`.
fn counted(outcomes: &[ActOutcome]) -> (usize, usize) {
    let written = outcomes
        .iter()
        .filter(|outcome| matches!(outcome, ActOutcome::Written(_)))
        .count();
    let taken = outcomes
        .iter()
        .filter(|outcome| matches!(outcome, ActOutcome::Taken(_)))
        .count();
    (written, taken)
}

#[tokio::test]
async fn sto_3_13_sto_3_14_two_moves_that_make_a_cycle_at_once_one_is_written() {
    let store = FakeStore::default();
    seed(
        &store,
        vec![shared("f_a", "A", None), shared("f_b", "B", None)],
    )
    .await;
    let shared_store = YieldingStore(&store);
    let (first, second) = (Ports::new(1), Ports::new(2));
    let witnesses = (
        Witness::new(&first.clock, 0),
        Witness::new(&second.clock, 0),
    );
    let condemned = Condemned::default();
    let a_under_b = moving("f_a", "A", "f_b", &condemned);
    let b_under_a = moving("f_b", "B", "f_a", &condemned);
    let sequence = folders_sequence().unwrap();
    let (writer_one, writer_two) = (first.writer(&shared_store), second.writer(&shared_store));
    let (one, two) = tokio::join!(
        run_act(&writer_one, &sequence, &a_under_b, &witnesses.0),
        run_act(&writer_two, &sequence, &b_under_a, &witnesses.1),
    );
    let outcomes = [one.unwrap(), two.unwrap()];
    assert_eq!(counted(&outcomes), (1, 1));
    assert_eq!(steps_of(&store, &sequence).await.len(), 2);
    let lost = if matches!(outcomes[0], ActOutcome::Taken(_)) {
        &a_under_b
    } else {
        &b_under_a
    };
    let third = Ports::new(3);
    let (writer, witness) = (third.writer(&store), Witness::new(&third.clock, 0));
    let again = run_act(&writer, &sequence, lost, &witness);
    assert_eq!(again.await.unwrap_err().code_text(), "CYX_LIB_FOLDER_CYCLE");
    let tree = read_tree(&store, &Lowercase).await.unwrap();
    let at_the_top = tree.folders().filter(|folder| folder.parent.is_none());
    assert_eq!(at_the_top.count(), 1);
    assert!(tree.folder(&id("f_a")).is_some());
}

#[tokio::test]
async fn sto_3_13_every_failure_of_the_store_while_the_tree_is_read_or_changed_is_answered() {
    let store = FakeStore::default();
    seed(
        &store,
        vec![shared("f_a", "A", None), shared("f_b", "B", None)],
    )
    .await;
    let read = async |cut: &dyn crate::store::ObjectStore| read_tree(cut, &Lowercase).await;
    assert!(crate::removal::tests::ports::every_cut(&store, read).await > 2);
    let ports = Ports::new(1);
    let witness = Witness::new(&ports.clock, 0);
    let condemned = Condemned::default();
    let act = moving("f_a", "A", "f_b", &condemned);
    let sequence = folders_sequence().unwrap();
    let moved = async |cut: &dyn crate::store::ObjectStore| {
        run_act(&ports.writer(cut), &sequence, &act, &witness).await
    };
    assert!(crate::removal::tests::ports::every_cut(&store, moved).await > 3);
}
