//! The state of an entry in storage and the entry delivered from it (CON-16.10, CON-16.23,
//! CON-48.1 to CON-48.5; test cases 3 and 4 of library-storage).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, canonical_bytes,
    read_document,
};
use ceyx_contracts::generated::{read_entry, write_entry};
use ceyx_roles::Level;
use ceyx_storage::sequence::StepHolding;
use ceyx_text::normalization::is_nfc;

use super::{act, dashboard, folder, id, read, seed};
use crate::entry::{
    EntryChange, entry_body, identity_of, read_entry as read_stored, state_of_body,
};
use crate::folder::tests::{Someone, World};

#[tokio::test]
async fn con_48_1_con_48_3_case_3_one_identity_of_the_body_and_a_may_per_person() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[("sales", Level::View)]).await;
    let admin = Someone::administrator();
    seed(&world, &dashboard("d_a", "Margin", &sales, &admin)).await;
    act(
        &world,
        &admin,
        &id("d_a"),
        EntryChange::Rename {
            name: "Gross margin".to_owned(),
            description: None,
        },
    )
    .await
    .unwrap();
    let stored = read_stored(world.store, &id("d_a")).await.unwrap().unwrap();
    let StepHolding::State(body) = StepHolding::State(entry_body(&stored.state).unwrap()) else {
        panic!("a state");
    };
    assert_eq!(identity_of(&body).unwrap(), stored.identity);
    let by_admin = read(&world, &admin, &id("d_a")).await.unwrap();
    let reader = Someone::author("ana", &["sales"]);
    let by_reader = read(&world, &reader, &id("d_a")).await.unwrap();
    assert_eq!(by_admin.identity, stored.identity);
    assert_eq!(by_reader.identity, stored.identity);
    assert_ne!(by_admin.may, by_reader.may);
    assert!(by_reader.draft.is_none());
    let draft = by_admin.draft.unwrap();
    assert_eq!(
        draft.identity.as_str(),
        format!("sha256:{}", "ab".repeat(32))
    );
    assert_eq!(draft.changed_at, by_admin.created.at);
    assert_eq!(stored.state.changed.as_str(), "2026-12-18T09:00:00.000Z");
}

#[tokio::test]
async fn con_48_2_case_4_a_body_whose_id_is_not_its_sequences_is_damaged() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let state = dashboard("d_b", "Margin", &sales, &Someone::administrator());
    let body = entry_body(&state).unwrap();
    let damaged = state_of_body(&body, &id("d_a")).unwrap_err();
    assert_eq!(damaged.code_text(), "CYX_STO_CORRUPT");
    assert_eq!(state_of_body(&body, &id("d_b")).unwrap(), state);
}

#[test]
fn con_48_5_a_state_over_its_limits_is_never_written() {
    let mut state = dashboard("d_a", "Margin", &id("f_sales"), &Someone::administrator());
    state.description = Some("x".repeat(2_001));
    assert!(entry_body(&state).is_err());
}

#[tokio::test]
async fn con_16_1_con_16_10_con_16_23_the_entry_delivered_reads_with_its_contract() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let admin = Someone::administrator();
    seed(&world, &dashboard("d_a", "Margin <b>", &sales, &admin)).await;
    let delivered = read(&world, &admin, &id("d_a")).await.unwrap();
    let bytes = canonical_bytes(&write_entry(&delivered));
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(65_536).unwrap(),
        depth: MaxDepth::new(8).unwrap(),
    };
    let read = read_document(&bytes, ContractName::Entry, &versions, limits, &is_nfc).unwrap();
    assert_eq!(read_entry(&read).unwrap(), delivered);
    assert_eq!(delivered.name, "Margin <b>");
    assert_eq!(delivered.folder, Some(sales));
}

#[test]
fn con_48_3_with_edit_the_draft_is_delivered_unless_it_is_the_published_version() {
    use ceyx_contracts::document::SafeInteger;
    use ceyx_contracts::generated::{
        EntryStateContentName, EntryStatePublished, EntryStateUsesItem, Identity,
    };
    use ceyx_roles::{Action, Actions};

    use crate::entry::{Received, deliver};

    let mut state = dashboard("d_a", "Margin", &id("f_sales"), &Someone::administrator());
    state.uses = Some(vec![EntryStateUsesItem {
        id: id("p_margin"),
        version: Identity::parse(&format!("sha256:{}", "cd".repeat(32))).unwrap(),
    }]);
    let identity = Identity::parse(&format!("sha256:{}", "ef".repeat(32))).unwrap();
    let may = Actions::of([Action::View, Action::Edit]);
    let received = Received {
        identity: &identity,
        may: &may,
        trash: None,
        used_in: None,
    };
    let draft = deliver(&state, &received).unwrap();
    assert_eq!(
        draft.draft.unwrap().identity.as_str(),
        format!("sha256:{}", "ab".repeat(32))
    );
    assert_eq!(draft.uses.unwrap()[0].id, id("p_margin"));
    state.published = Some(EntryStatePublished {
        at: state.created.at.clone(),
        by: state.created.by.clone(),
        content: EntryStateContentName {
            generation: SafeInteger::new(0).unwrap(),
            sha256: "ab".repeat(32),
        },
        note: Some("first".to_owned()),
    });
    let published = deliver(&state, &received).unwrap();
    assert!(published.draft.is_none());
    assert_eq!(published.published.unwrap().note.as_deref(), Some("first"));
}

#[tokio::test]
async fn con_16_14_an_entry_never_stored_holds_no_name() {
    use ceyx_storage::claim::{ClaimHolders, ClaimName};
    use ceyx_storage::tree::NameForm;

    use crate::entry::claim::{EntryHolders, kind_of};
    use crate::folder::tests::Lowercase;

    assert!(kind_of("report").is_none());
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let holders = EntryHolders {
        store: world.store,
        forms: &Lowercase,
    };
    let claim = ClaimName::new(
        &sales,
        kind_of("dashboard").unwrap(),
        &Lowercase.form("Margin"),
    )
    .unwrap();
    assert!(!holders.holds(&id("d_ghost"), &claim).await.unwrap());
    seed(
        &world,
        &dashboard("d_a", "Margin", &sales, &Someone::administrator()),
    )
    .await;
    assert!(holders.holds(&id("d_a"), &claim).await.unwrap());
}

#[test]
fn con_48_2_a_body_of_another_contract_is_damaged() {
    let grants = crate::folder::grants_body(&[]).unwrap();
    let damaged = state_of_body(&grants, &id("d_a")).unwrap_err();
    assert_eq!(damaged.code_text(), "CYX_STO_CORRUPT");
}
