//! `set_grants` and the acts tried (CON-17.1, CON-17.4, CON-17.6, CON-17.11, CON-51, CON-63;
//! test cases 7, 14, 15 and 16 of library-and-access).

use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::{AccessPreviewChangeAfter, AccessPreviewChangeBefore};
use ceyx_roles::{Acting, Action, Actions, Grant, Level};

use super::{Someone, World, code};
use crate::folder::{
    GrantsRequest, TreeRequest, grants_body, set_grants, try_move_folder, try_set_grants,
};

/// The grants of `pairs`.
fn grants_of(pairs: &[(&str, Level)]) -> Vec<Grant> {
    pairs
        .iter()
        .map(|(group, level)| Grant {
            group: (*group).to_owned(),
            level: *level,
        })
        .collect()
}

/// Sets the grants `pairs` on `folder` as the administrator.
pub(crate) async fn grant(world: &World, folder: &Identifier, pairs: &[(&str, Level)]) {
    let request = GrantsRequest {
        folder: folder.clone(),
        on: world.on(folder).await,
        grants: grants_of(pairs),
    };
    let admin = Someone::administrator();
    set_grants(world.acts(), &admin.requester(), &world.declared, &request)
        .await
        .unwrap();
}

#[tokio::test]
async fn con_51_1_con_51_2_set_grants_writes_the_whole_list_in_its_order() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let folder = world.create(&admin, None, "Sales").await;
    grant(
        &world,
        &folder,
        &[("sales", Level::Edit), ("finance", Level::View)],
    )
    .await;
    let sequence = format!("grants/{}", folder.as_str());
    assert_eq!(world.steps(&sequence), 1);
    let read = world.read(&admin, &folder).await.unwrap();
    let groups: Vec<&str> = read
        .grants
        .as_ref()
        .unwrap()
        .iter()
        .map(|grant| grant.group.as_str())
        .collect();
    assert_eq!(groups, ["sales", "finance"]);
    grant(&world, &folder, &[]).await;
    assert_eq!(world.steps(&sequence), 2);
    assert!(
        world
            .read(&admin, &folder)
            .await
            .unwrap()
            .grants
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn con_17_1_case_14_a_grant_to_a_group_not_declared_is_refused() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let folder = world.create(&admin, None, "Sales").await;
    let request = GrantsRequest {
        folder: folder.clone(),
        on: world.on(&folder).await,
        grants: grants_of(&[("marketing", Level::View)]),
    };
    let refused = set_grants(world.acts(), &admin.requester(), &world.declared, &request).await;
    assert_eq!(code(refused), "CYX_LIB_GROUP_UNKNOWN");
    assert_eq!(world.steps(&format!("grants/{}", folder.as_str())), 0);
}

#[tokio::test]
async fn con_17_10_case_7_a_program_never_sets_grants_and_grant_is_needed() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let folder = world.create(&admin, None, "Sales").await;
    grant(&world, &folder, &[("sales", Level::Edit)]).await;
    let request = GrantsRequest {
        folder: folder.clone(),
        on: world.on(&folder).await,
        grants: Vec::new(),
    };
    let scopes: &'static Actions = Box::leak(Box::new(Actions::of(Action::ALL)));
    let mut program = Someone::administrator();
    program.acting = Acting::Program(scopes);
    let by_program = set_grants(
        world.acts(),
        &program.requester(),
        &world.declared,
        &request,
    )
    .await;
    assert_eq!(code(by_program), "CYX_LIB_PROGRAM_NOT_ALLOWED");
    let editor = Someone::author("ana", &["sales"]);
    let without = set_grants(world.acts(), &editor.requester(), &world.declared, &request).await;
    assert_eq!(code(without), "CYX_LIB_NOT_ALLOWED");
}

#[tokio::test]
async fn con_17_6_case_16_grants_and_effective_only_with_grant() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let top = world.create(&admin, None, "Company").await;
    let sales = world.create(&admin, Some(&top), "Sales").await;
    grant(&world, &top, &[("sales", Level::Manage)]).await;
    grant(
        &world,
        &sales,
        &[("finance", Level::View), ("bi-readers", Level::Edit)],
    )
    .await;
    let editor = Someone::author("eva", &["finance"]);
    let seen = world.read(&editor, &sales).await.unwrap();
    assert_eq!(seen.name, "Sales");
    assert!(seen.grants.is_none() && seen.effective.is_none());
    assert_eq!(
        seen.may
            .iter()
            .map(|action| action.as_str())
            .collect::<Vec<_>>(),
        ["view"]
    );
    let manager = Someone::author("ana", &["sales"]);
    let as_manager = world.read(&manager, &sales).await.unwrap();
    let effective: Vec<(&str, &str, &str)> = as_manager
        .effective
        .as_ref()
        .unwrap()
        .iter()
        .map(|row| (row.group.as_str(), row.level.as_str(), row.from.as_str()))
        .collect();
    assert_eq!(
        effective,
        [
            ("bi-readers", "view", sales.as_str()),
            ("finance", "view", sales.as_str()),
            ("sales", "manage", top.as_str()),
        ]
    );
    assert_eq!(as_manager.grants.unwrap().len(), 2);
}

#[tokio::test]
async fn con_17_4_case_15_set_grants_tried_lists_who_gains_and_loses_and_changes_nothing() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let top = world.create(&admin, None, "Sales").await;
    let child = world.create(&admin, Some(&top), "Europe").await;
    grant(
        &world,
        &top,
        &[("sales", Level::View), ("finance", Level::View)],
    )
    .await;
    let (tree_steps, records) = (world.steps("folders"), world.steps("activity"));
    let request = GrantsRequest {
        folder: top.clone(),
        on: world.on(&top).await,
        grants: grants_of(&[("finance", Level::Edit)]),
    };
    let preview = try_set_grants(world.acts(), &admin.requester(), &world.declared, &request)
        .await
        .unwrap();
    let rows: Vec<(&str, &str, Option<&str>, Option<&str>)> = preview
        .changes
        .iter()
        .map(|change| {
            (
                change.folder.as_ref().unwrap().as_str(),
                change.group.as_str(),
                change.before.map(AccessPreviewChangeBefore::as_str),
                change.after.map(AccessPreviewChangeAfter::as_str),
            )
        })
        .collect();
    let mut expected = vec![
        (child.as_str(), "finance", Some("view"), Some("edit")),
        (child.as_str(), "sales", Some("view"), None),
        (top.as_str(), "finance", Some("view"), Some("edit")),
        (top.as_str(), "sales", Some("view"), None),
    ];
    expected.sort_unstable();
    assert_eq!(rows, expected);
    assert!(preview.changes_omitted.is_none());
    assert_eq!(
        (world.steps("folders"), world.steps("activity")),
        (tree_steps, records)
    );
    assert_eq!(world.steps(&format!("grants/{}", top.as_str())), 1);
}

#[tokio::test]
async fn con_17_4_move_folder_tried_lists_the_access_it_would_change() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let (from, to) = (
        world.create(&admin, None, "From").await,
        world.create(&admin, None, "To").await,
    );
    let moved = world.create(&admin, Some(&from), "Moved").await;
    grant(&world, &from, &[("sales", Level::View)]).await;
    grant(&world, &to, &[("finance", Level::Edit)]).await;
    let on = world.on(&moved).await;
    let preview = try_move_folder(world.acts(), &admin.requester(), &moved, &on, Some(&to))
        .await
        .unwrap();
    let rows: Vec<(&str, Option<&str>, Option<&str>)> = preview
        .changes
        .iter()
        .map(|change| {
            (
                change.group.as_str(),
                change.before.map(AccessPreviewChangeBefore::as_str),
                change.after.map(AccessPreviewChangeAfter::as_str),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("finance", None, Some("edit")),
            ("sales", Some("view"), None)
        ]
    );
    assert_eq!(
        world.tree().await.folder(&moved).unwrap().parent.as_ref(),
        Some(&from)
    );
}

#[tokio::test]
async fn con_51_1_a_folder_in_the_trash_bin_keeps_its_grants_and_takes_no_more() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let folder = world.create(&admin, None, "Sales").await;
    grant(&world, &folder, &[("sales", Level::View)]).await;
    let on = world.on(&folder).await;
    let delete = TreeRequest::Delete {
        folder: folder.clone(),
        on: on.clone(),
    };
    world.act(&admin, delete).await.unwrap();
    assert_eq!(world.steps(&format!("grants/{}", folder.as_str())), 1);
    let request = GrantsRequest {
        folder,
        on,
        grants: Vec::new(),
    };
    let after = set_grants(world.acts(), &admin.requester(), &world.declared, &request).await;
    assert_eq!(code(after), "CYX_LIB_WRONG_STATE");
    let stranger = Someone::author("ana", &["finance"]);
    let hidden = set_grants(
        world.acts(),
        &stranger.requester(),
        &world.declared,
        &request,
    )
    .await;
    assert_eq!(code(hidden), "CYX_LIB_NOT_FOUND");
}

#[tokio::test]
async fn con_17_10_grants_on_a_folder_not_seen_or_on_a_state_gone_are_refused() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let folder = world.create(&admin, None, "Sales").await;
    let on = world.on(&folder).await;
    grant(&world, &folder, &[("sales", Level::View)]).await;
    let request = GrantsRequest {
        folder,
        on,
        grants: Vec::new(),
    };
    let stale = set_grants(world.acts(), &admin.requester(), &world.declared, &request).await;
    assert_eq!(code(stale), "CYX_LIB_STATE_CHANGED");
    let stranger = Someone::author("ana", &["finance"]);
    let hidden = set_grants(
        world.acts(),
        &stranger.requester(),
        &world.declared,
        &request,
    )
    .await;
    assert_eq!(code(hidden), "CYX_LIB_NOT_FOUND");
}

#[test]
fn con_17_11_con_51_3_a_list_of_more_than_100_grants_is_never_written() {
    let hundred: Vec<Grant> = (0..100)
        .map(|index| Grant {
            group: format!("group-{index}"),
            level: Level::View,
        })
        .collect();
    assert!(grants_body(&hundred).is_ok());
    let mut more = hundred;
    more.push(Grant {
        group: "one-more".to_owned(),
        level: Level::View,
    });
    assert!(grants_body(&more).is_err());
}
