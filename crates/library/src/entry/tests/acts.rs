//! The acts on an entry (CON-16.2, CON-16.3, CON-16.9, CON-16.12, CON-16.14, CON-16.20,
//! CON-16.21, CON-16.24, ROL-3.5; test cases 1, 2, 7, 11 and 31 of library-and-access).

use ceyx_roles::{Acting, Actions, Level};

use super::{act, dashboard, folder, id, on, read, seed};
use crate::entry::{EntryChange, EntryRequest, run_entry_act};
use crate::folder::personal_folder_id;
use crate::folder::tests::{Someone, World, code};

#[tokio::test]
async fn con_16_12_rename_set_tags_and_endorse_change_the_state_and_are_recorded() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let admin = Someone::administrator();
    seed(&world, &dashboard("d_a", "Margin", &sales, &admin)).await;
    let records = world.steps("activity");
    let renamed = act(
        &world,
        &admin,
        &id("d_a"),
        EntryChange::Rename {
            name: "Gross margin".to_owned(),
            description: Some("By month.".to_owned()),
        },
    )
    .await
    .unwrap();
    assert_eq!(renamed.name, "Gross margin");
    assert_eq!(renamed.description.as_deref(), Some("By month."));
    assert!(world.steps("activity") > records);
    let tags = vec!["sales".to_owned(), "monthly".to_owned()];
    let tagged = act(
        &world,
        &admin,
        &id("d_a"),
        EntryChange::SetTags { tags: tags.clone() },
    )
    .await
    .unwrap();
    assert_eq!(tagged.tags, Some(tags));
    let endorsed = act(&world, &admin, &id("d_a"), EntryChange::Endorse)
        .await
        .unwrap();
    assert!(endorsed.endorsed.is_some());
    let removed = act(&world, &admin, &id("d_a"), EntryChange::RemoveEndorsement)
        .await
        .unwrap();
    assert!(removed.endorsed.is_none());
    assert_eq!(world.steps("entries/d_a"), 5);
}

#[tokio::test]
async fn con_16_9_case_2_a_rename_made_on_an_old_state_changes_nothing() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let admin = Someone::administrator();
    seed(&world, &dashboard("d_a", "Margin", &sales, &admin)).await;
    let old = on(&world, &id("d_a")).await;
    act(
        &world,
        &admin,
        &id("d_a"),
        EntryChange::SetTags {
            tags: vec!["one".to_owned()],
        },
    )
    .await
    .unwrap();
    let request = EntryRequest {
        entry: id("d_a"),
        on: old,
        change: EntryChange::Rename {
            name: "Other".to_owned(),
            description: None,
        },
    };
    let stale = run_entry_act(world.acts(), &admin.requester(), &request, &super::NoUses).await;
    assert_eq!(code(stale), "CYX_LIB_STATE_CHANGED");
    assert_eq!(world.steps("entries/d_a"), 2);
}

#[tokio::test]
async fn con_16_3_con_16_14_case_1_a_name_of_the_folder_in_another_case_is_taken() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let admin = Someone::administrator();
    seed(&world, &dashboard("d_a", "Sales", &sales, &admin)).await;
    seed(&world, &dashboard("d_b", "Margin", &sales, &admin)).await;
    let rename = EntryChange::Rename {
        name: "SALES".to_owned(),
        description: None,
    };
    assert_eq!(
        code(act(&world, &admin, &id("d_b"), rename).await),
        "CYX_LIB_NAME_TAKEN"
    );
    let other = folder(&world, "Finance", &[]).await;
    act(
        &world,
        &admin,
        &id("d_a"),
        EntryChange::Move { folder: other },
    )
    .await
    .unwrap();
    let rename = EntryChange::Rename {
        name: "SALES".to_owned(),
        description: None,
    };
    assert_eq!(
        act(&world, &admin, &id("d_b"), rename).await.unwrap().name,
        "SALES"
    );
}

#[tokio::test]
async fn con_16_2_renaming_and_moving_keep_the_address_of_the_entry() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let finance = folder(&world, "Finance", &[]).await;
    let admin = Someone::administrator();
    seed(&world, &dashboard("d_a", "Margin", &sales, &admin)).await;
    act(
        &world,
        &admin,
        &id("d_a"),
        EntryChange::Move {
            folder: finance.clone(),
        },
    )
    .await
    .unwrap();
    let moved = read(&world, &admin, &id("d_a")).await.unwrap();
    assert_eq!((moved.id, moved.folder), (id("d_a"), Some(finance)));
}

#[tokio::test]
async fn rol_3_5_moving_needs_edit_on_the_folder_left_and_on_the_folder_reached() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[("sales", Level::Edit)]).await;
    let shared = folder(&world, "Company", &[("sales", Level::View)]).await;
    let author = Someone::author("ana", &["sales"]);
    seed(&world, &dashboard("d_a", "Margin", &sales, &author)).await;
    let refused = act(
        &world,
        &author,
        &id("d_a"),
        EntryChange::Move { folder: shared },
    )
    .await;
    assert_eq!(code(refused), "CYX_LIB_NOT_ALLOWED");
    let own = personal_folder_id(&author.owner()).unwrap();
    let moved = act(
        &world,
        &author,
        &id("d_a"),
        EntryChange::Move {
            folder: own.clone(),
        },
    )
    .await
    .unwrap();
    assert_eq!(moved.folder, Some(own.clone()));
    assert!(world.tree().await.folder(&own).is_some());
    let back = act(
        &world,
        &author,
        &id("d_a"),
        EntryChange::Move {
            folder: sales.clone(),
        },
    )
    .await
    .unwrap();
    assert_eq!(back.folder, Some(sales));
}

#[tokio::test]
async fn con_16_21_case_11_a_group_that_lost_edit_cannot_rename_a_second_later() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[("sales", Level::Edit)]).await;
    let author = Someone::author("ana", &["sales"]);
    seed(&world, &dashboard("d_a", "Margin", &sales, &author)).await;
    crate::folder::tests::grants::grant(&world, &sales, &[("sales", Level::View)]).await;
    let rename = EntryChange::Rename {
        name: "Other".to_owned(),
        description: None,
    };
    assert_eq!(
        code(act(&world, &author, &id("d_a"), rename).await),
        "CYX_LIB_NOT_ALLOWED"
    );
}

#[tokio::test]
async fn con_16_24_case_31_an_act_whose_state_does_not_take_it_is_refused() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[("sales", Level::Manage)]).await;
    let manager = Someone::author("ana", &["sales"]);
    seed(&world, &dashboard("d_a", "Margin", &sales, &manager)).await;
    assert_eq!(
        code(act(&world, &manager, &id("d_a"), EntryChange::Recover).await),
        "CYX_LIB_WRONG_STATE"
    );
    act(&world, &manager, &id("d_a"), EntryChange::Endorse)
        .await
        .unwrap();
    assert_eq!(
        code(act(&world, &manager, &id("d_a"), EntryChange::Endorse).await),
        "CYX_LIB_WRONG_STATE"
    );
    act(&world, &manager, &id("d_a"), EntryChange::Delete)
        .await
        .unwrap();
    let rename = EntryChange::Rename {
        name: "Other".to_owned(),
        description: None,
    };
    assert_eq!(
        code(act(&world, &manager, &id("d_a"), rename).await),
        "CYX_LIB_WRONG_STATE"
    );
}

#[tokio::test]
async fn con_16_20_case_7_a_program_never_deletes_and_never_moves_into_a_shared_folder() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let finance = folder(&world, "Finance", &[]).await;
    let admin = Someone::administrator();
    seed(&world, &dashboard("d_a", "Margin", &sales, &admin)).await;
    let scopes: &'static Actions = Box::leak(Box::new(Actions::of(ceyx_roles::Action::ALL)));
    let mut program = Someone::administrator();
    program.acting = Acting::Program(scopes);
    assert_eq!(
        code(act(&world, &program, &id("d_a"), EntryChange::Delete).await),
        "CYX_LIB_PROGRAM_NOT_ALLOWED"
    );
    assert_eq!(
        code(
            act(
                &world,
                &program,
                &id("d_a"),
                EntryChange::Move { folder: finance }
            )
            .await
        ),
        "CYX_LIB_PROGRAM_NOT_ALLOWED"
    );
}

#[tokio::test]
async fn err_1_5_con_13_4_what_does_not_exist_and_what_may_not_be_seen_answer_the_same() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let admin = Someone::administrator();
    seed(&world, &dashboard("d_a", "Margin", &sales, &admin)).await;
    let reader = Someone::reader("rui", &["bi-readers"]);
    let hidden = read(&world, &reader, &id("d_a")).await.unwrap_err();
    let absent = read(&world, &reader, &id("d_none")).await.unwrap_err();
    assert_eq!(hidden, absent);
    assert_eq!(hidden.code_text(), "CYX_LIB_NOT_FOUND");
    let rename = EntryChange::Rename {
        name: "Other".to_owned(),
        description: None,
    };
    let request = EntryRequest {
        entry: id("d_none"),
        on: on(&world, &id("d_a")).await,
        change: rename,
    };
    let refused = run_entry_act(world.acts(), &reader.requester(), &request, &super::NoUses).await;
    assert_eq!(code(refused), "CYX_LIB_NOT_FOUND");
}

#[tokio::test]
async fn con_16_12_con_17_4_a_move_tried_lists_who_gains_access_and_changes_nothing() {
    let world = World::new().await;
    let finance = folder(&world, "Finance", &[("finance", Level::View)]).await;
    let admin = Someone::administrator();
    let own = crate::folder::personal_folder_id(&admin.owner()).unwrap();
    let sales = folder(&world, "Sales", &[]).await;
    seed(&world, &dashboard("d_a", "Margin", &sales, &admin)).await;
    act(
        &world,
        &admin,
        &id("d_a"),
        EntryChange::Move { folder: own },
    )
    .await
    .unwrap();
    let steps = world.steps("entries/d_a");
    let records = world.steps("activity");
    let request = EntryRequest {
        entry: id("d_a"),
        on: on(&world, &id("d_a")).await,
        change: EntryChange::Move { folder: finance },
    };
    let tried = crate::entry::try_move_entry(world.acts(), &admin.requester(), &request)
        .await
        .unwrap();
    assert_eq!(tried.act.as_str(), "move");
    assert_eq!(tried.changes.len(), 1);
    let change = &tried.changes[0];
    assert_eq!(
        (change.group.as_str(), change.entry.clone()),
        ("finance", Some(id("d_a")))
    );
    assert_eq!(
        change
            .after
            .map(ceyx_contracts::generated::AccessPreviewChangeAfter::as_str),
        Some("view")
    );
    assert!(change.before.is_none() && change.folder.is_none());
    assert_eq!(world.steps("entries/d_a"), steps);
    assert_eq!(world.steps("activity"), records);
}

/// Two dashboards the person may view use the library panel.
struct TwoUses;

impl crate::entry::PanelUses for TwoUses {
    fn used_in(
        &self,
        _: &ceyx_contracts::document::Identifier,
    ) -> Result<Vec<ceyx_contracts::document::Identifier>, ceyx_contracts::error::Failure> {
        Ok(vec![id("d_a"), id("d_b")])
    }
}

#[tokio::test]
async fn con_16_12_case_9_a_library_panel_in_use_is_not_deleted() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let admin = Someone::administrator();
    let mut panel = dashboard("lp_margin", "Margin card", &sales, &admin);
    panel.kind = ceyx_contracts::generated::EntryStateKind::LibraryPanel;
    seed(&world, &panel).await;
    let request = EntryRequest {
        entry: id("lp_margin"),
        on: on(&world, &id("lp_margin")).await,
        change: EntryChange::Delete,
    };
    let records = world.steps("activity");
    let outcome = run_entry_act(world.acts(), &admin.requester(), &request, &TwoUses)
        .await
        .unwrap();
    assert_eq!(
        outcome,
        crate::entry::EntryOutcome::PanelInUse(vec![id("d_a"), id("d_b")])
    );
    assert_eq!(world.steps("entries/lp_margin"), 1);
    assert_eq!(world.steps("activity"), records);
}

#[tokio::test]
async fn con_17_4_a_move_to_a_folder_not_seen_or_to_another_s_personal_folder_finds_none() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[("sales", Level::Edit)]).await;
    let board = folder(&world, "Board", &[]).await;
    let author = Someone::author("ana", &["sales"]);
    seed(&world, &dashboard("d_a", "Margin", &sales, &author)).await;
    let hidden = act(
        &world,
        &author,
        &id("d_a"),
        EntryChange::Move { folder: board },
    )
    .await;
    assert_eq!(code(hidden), "CYX_LIB_NOT_FOUND");
    let theirs = personal_folder_id(&Someone::author("rui", &["sales"]).owner()).unwrap();
    let other = act(
        &world,
        &author,
        &id("d_a"),
        EntryChange::Move { folder: theirs },
    )
    .await;
    assert_eq!(code(other), "CYX_LIB_NOT_FOUND");
    let own = personal_folder_id(&author.owner()).unwrap();
    let request = EntryRequest {
        entry: id("d_a"),
        on: on(&world, &id("d_a")).await,
        change: EntryChange::Move { folder: own },
    };
    let tried = crate::entry::try_move_entry(world.acts(), &author.requester(), &request)
        .await
        .unwrap();
    assert_eq!(tried.act.as_str(), "move");
}
