//! The step `storage.layout` of `ceyx check` (ADM-2.3, STO-11.15), on stores built in a local
//! folder (issue #184).

use super::store_cases::{TestStore, edit_body};
use super::{command_arguments, folder_store, run_installation};
use crate::ExitStatus;

/// The lines before `storage.layout` on a local folder.
const BEFORE_LAYOUT: &str = "ok configuration\nok secrets\nok storage.folder\nok storage.proof\n";

/// Runs `ceyx check` on a new store folder `name`, after `prepare` wrote to it.
fn check_store(name: &str, prepare: impl FnOnce(&TestStore)) -> super::Outcome {
    let (folder, configuration) = folder_store(name);
    prepare(&TestStore::open(&folder, 0));
    run_installation(&command_arguments(&["check"], &configuration, &[]))
}

#[test]
fn adm_2_3_sto_11_15_a_store_of_layout_1_passes_storage_layout() {
    let outcome = check_store("layout-one", |store| store.layout(1));
    assert_eq!(
        outcome.output,
        format!("{BEFORE_LAYOUT}ok storage.layout\npassed\n")
    );
    assert_eq!(outcome.status, ExitStatus::Passed);
}

#[test]
fn adm_2_3_sto_11_15_a_store_of_layout_2_fails_storage_layout_as_newer() {
    let outcome = check_store("layout-two", |store| store.layout(2));
    assert_eq!(
        outcome.output,
        format!("{BEFORE_LAYOUT}FAIL storage.layout CYX_STO_LAYOUT_NEWER\nfailed\n")
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(outcome.status.code(), 1);
}

#[test]
fn adm_2_3_sto_11_15_a_layout_step_of_another_contract_fails_storage_layout() {
    let outcome = check_store("layout-other", |store| {
        store.state("layout", edit_body(None));
    });
    assert_eq!(
        outcome.output,
        format!("{BEFORE_LAYOUT}FAIL storage.layout CYX_STO_CORRUPT\nfailed\n")
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
}

#[test]
fn adm_2_3_sto_11_15_storage_layout_writes_nothing_to_the_store() {
    let (folder, configuration) = folder_store("layout-nothing-written");
    let store = TestStore::open(&folder, 0);
    store.layout(1);
    let before = store.contents();
    let outcome = run_installation(&command_arguments(&["check"], &configuration, &[]));
    assert_eq!(outcome.status, ExitStatus::Passed);
    let after: Vec<_> = store
        .contents()
        .into_iter()
        .filter(|(name, _)| !name.starts_with("proof/"))
        .collect();
    assert_eq!(after, before);
}

#[test]
fn adm_7_18_test_case_26_a_store_of_an_older_layout_prints_the_change_before_an_upgrade() {
    use crate::layout_step::{WRITTEN_LAYOUT, print_layout, read_layout};
    use crate::lines::Lines;
    use crate::tests::store_cases::block;

    let (folder, _) = folder_store("layout-upgrade");
    let store = TestStore::open(&folder, 0);
    let printed = |written| {
        let held = block(read_layout(&store.folder)).unwrap();
        let mut output = Vec::new();
        print_layout(held, written, &mut Lines::new(&mut output)).unwrap();
        String::from_utf8(output).unwrap()
    };
    assert_eq!(printed(WRITTEN_LAYOUT), "ok storage.layout\n");
    assert_eq!(printed(2), "ok storage.layout\n");
    store.layout(1);
    assert_eq!(printed(WRITTEN_LAYOUT), "ok storage.layout\n");
    assert_eq!(printed(2), "ok storage.layout changes 1 2\n");
}
