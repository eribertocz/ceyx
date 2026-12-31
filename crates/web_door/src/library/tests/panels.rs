//! A library panel through the routes: how many dashboards the person may view use it, and its
//! deletion refused while one does, with those dashboards (CON-16.4, CON-16.12).

use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::generated::{
    EntryStateContentName, EntryStateContract, EntryStateCreated, EntryStateDocument,
    EntryStateKind, EntryStatePerson, EntryStateUsesItem, Identity, Instant,
};
use ceyx_library::entry::{entry_body, entry_sequence};
use ceyx_storage::sequence::{NewStep, StepHolding, WriteOutcome};

use super::{ISSUER, Server, administrator, asked, body_of, code_of, create_folder, member};

/// The state of the entry `id` of `kind`, named `name`, in `folder`.
pub(super) fn state(
    id: &str,
    kind: EntryStateKind,
    name: &str,
    folder: &str,
) -> EntryStateDocument {
    let at = Instant::parse("2026-12-18T09:00:00.000Z").unwrap();
    EntryStateDocument {
        changed: at.clone(),
        contract: EntryStateContract::CeyxEntryState,
        contract_version: "1.0.0".to_owned(),
        created: EntryStateCreated {
            at,
            by: EntryStatePerson {
                issuer: ISSUER.to_owned(),
                subject: "ada".to_owned(),
            },
        },
        description: None,
        draft: None,
        endorsed: None,
        first_version: EntryStateContentName {
            generation: SafeInteger::new(0).unwrap(),
            sha256: "ab".repeat(32),
        },
        folder: Identifier::parse(folder).unwrap(),
        id: Identifier::parse(id).unwrap(),
        kind,
        name: name.to_owned(),
        published: None,
        search: None,
        tags: None,
        trash: None,
        uses: None,
    }
}

/// Stores `state` as the first step of its entry.
pub(super) async fn seed(server: &Server, state: &EntryStateDocument) {
    let step = NewStep {
        holding: StepHolding::State(entry_body(state).unwrap()),
        record_id: None,
        claim: None,
    };
    let written = server
        .writer
        .write(&entry_sequence(&state.id).unwrap(), None, step)
        .await
        .unwrap();
    assert!(matches!(written, WriteOutcome::Written(_)));
}

#[tokio::test]
async fn con_16_12_a_library_panel_in_use_is_not_deleted_and_names_who_uses_it() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    seed(
        &server,
        &state("p_margin", EntryStateKind::LibraryPanel, "Margin", &folder),
    )
    .await;
    let mut dashboard = state("d_sales", EntryStateKind::Dashboard, "Sales", &folder);
    dashboard.uses = Some(vec![EntryStateUsesItem {
        id: Identifier::parse("p_margin").unwrap(),
        version: Identity::parse(&format!("sha256:{}", "cd".repeat(32))).unwrap(),
    }]);
    seed(&server, &dashboard).await;
    let read = body_of(
        &server
            .get(administrator(), "/api/v1/entries/p_margin")
            .await,
    );
    assert!(read.contains("\"used_in\":1"), "{read}");
    let on = member(&read, "identity").unwrap();
    let body = asked("delete", &format!(",\"on\":\"{on}\""));
    let reply = server
        .json(
            administrator(),
            "POST",
            "/api/v1/entries/p_margin/acts",
            &body,
        )
        .await;
    assert_eq!(code_of(&reply).as_deref(), Some("CYX_LIB_PANEL_IN_USE"));
    assert!(format!("{reply:?}").contains("d_sales"), "{reply:?}");
}
