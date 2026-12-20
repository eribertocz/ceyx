//! The acts on the structure of folders (CON-17.9, CON-17.10; test cases 13, 14 and 31 of
//! library-and-access, 3 and 4 of roles-and-permissions).

use super::{LEVELS, Someone, World, code};
use crate::folder::{HeldEntries, TreeOutcome, TreeRequest};

#[tokio::test]
async fn con_17_10_each_act_is_one_step_of_the_tree_recorded_first() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let records_before = world.steps("activity");
    let sales = world.create(&admin, None, "Sales").await;
    assert_eq!(world.steps("folders"), 1);
    assert!(world.steps("activity") > records_before);
    let on = world.on(&sales).await;
    let renamed = TreeRequest::Rename {
        folder: sales.clone(),
        on,
        name: "Revenue".to_owned(),
    };
    assert_eq!(
        world.act(&admin, renamed).await.unwrap(),
        TreeOutcome::Done(sales.clone())
    );
    assert_eq!(world.tree().await.folder(&sales).unwrap().name, "Revenue");
    assert_eq!(world.steps("folders"), 2);
    assert!(sales.as_str().starts_with("f_") && sales.as_str().len() == 34);
}

#[tokio::test]
async fn con_17_10_an_act_on_an_old_state_is_refused() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let sales = world.create(&admin, None, "Sales").await;
    let old = world.on(&sales).await;
    let first = TreeRequest::Rename {
        folder: sales.clone(),
        on: old.clone(),
        name: "A".to_owned(),
    };
    world.act(&admin, first).await.unwrap();
    let again = TreeRequest::Rename {
        folder: sales,
        on: old,
        name: "B".to_owned(),
    };
    assert_eq!(
        code(world.act(&admin, again).await),
        "CYX_LIB_STATE_CHANGED"
    );
}

#[tokio::test]
async fn rol_9_3_rol_9_4_who_may_create_rename_and_delete_folders() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let author = Someone::author("ana", &["sales"]);
    let top = world.create(&admin, None, "Company").await;
    let refused = TreeRequest::Create {
        parent: None,
        name: "Mine".to_owned(),
    };
    assert_eq!(
        code(world.act(&author, refused).await),
        "CYX_LIB_NOT_ALLOWED"
    );
    let inside = TreeRequest::Create {
        parent: Some(top.clone()),
        name: "Sales".to_owned(),
    };
    assert_eq!(code(world.act(&author, inside).await), "CYX_LIB_NOT_FOUND");
    super::grants::grant(&world, &top, &[("sales", ceyx_roles::Level::Edit)]).await;
    let inside = TreeRequest::Create {
        parent: Some(top.clone()),
        name: "Sales".to_owned(),
    };
    assert_eq!(
        code(world.act(&author, inside).await),
        "CYX_LIB_NOT_ALLOWED"
    );
    super::grants::grant(&world, &top, &[("sales", ceyx_roles::Level::Manage)]).await;
    let sales = world.create(&author, Some(&top), "Sales").await;
    let on = world.on(&sales).await;
    let delete = TreeRequest::Delete {
        folder: sales.clone(),
        on,
        entries: HeldEntries::None,
    };
    assert_eq!(
        world.act(&author, delete).await.unwrap(),
        TreeOutcome::Done(sales.clone())
    );
    assert!(world.tree().await.folder(&sales).is_none());
    let on = world.on(&top).await;
    let top_rename = TreeRequest::Rename {
        folder: top,
        on,
        name: "Group".to_owned(),
    };
    assert_eq!(
        code(world.act(&author, top_rename).await),
        "CYX_LIB_NOT_ALLOWED"
    );
}

#[tokio::test]
async fn con_17_7_a_folder_with_content_is_handed_back_and_nothing_is_written() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let top = world.create(&admin, None, "Company").await;
    world.create(&admin, Some(&top), "Sales").await;
    let steps = world.steps("folders");
    let on = world.on(&top).await;
    let with_folder = TreeRequest::Delete {
        folder: top.clone(),
        on,
        entries: HeldEntries::None,
    };
    assert_eq!(
        world.act(&admin, with_folder).await.unwrap(),
        TreeOutcome::HoldsContent
    );
    let leaf = world.create(&admin, None, "Leaf").await;
    let on = world.on(&leaf).await;
    let with_entries = TreeRequest::Delete {
        folder: leaf,
        on,
        entries: HeldEntries::Some,
    };
    assert_eq!(
        world.act(&admin, with_entries).await.unwrap(),
        TreeOutcome::HoldsContent
    );
    assert_eq!(world.steps("folders"), steps + 1);
}

#[tokio::test]
async fn con_17_9_two_crossed_moves_at_once_one_is_done_the_other_is_a_cycle() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let (folder_a, folder_b) = (
        world.create(&admin, None, "A").await,
        world.create(&admin, None, "B").await,
    );
    let (on_a, on_b) = (world.on(&folder_a).await, world.on(&folder_b).await);
    let a_into_b = TreeRequest::Move {
        folder: folder_a.clone(),
        on: on_a,
        parent: Some(folder_b.clone()),
    };
    let b_into_a = TreeRequest::Move {
        folder: folder_b.clone(),
        on: on_b,
        parent: Some(folder_a.clone()),
    };
    let (one, two) = tokio::join!(world.act(&admin, a_into_b), world.act(&admin, b_into_a));
    let outcomes = [one, two];
    assert_eq!(outcomes.iter().filter(|outcome| outcome.is_ok()).count(), 1);
    let failed = outcomes.into_iter().find(Result::is_err).unwrap();
    assert_eq!(code(failed), "CYX_LIB_FOLDER_CYCLE");
}

#[tokio::test]
async fn con_17_9_a_folder_at_level_9_is_refused_with_depth() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let mut parent = None;
    for level in 1..=LEVELS {
        parent = Some(
            world
                .create(&admin, parent.as_ref(), &format!("Level {level}"))
                .await,
        );
    }
    let ninth = TreeRequest::Create {
        parent,
        name: "Level 9".to_owned(),
    };
    assert_eq!(code(world.act(&admin, ninth).await), "CYX_LIB_DEPTH");
}

#[tokio::test]
async fn con_17_9_names_among_siblings_are_decided_by_the_tree() {
    let world = World::new().await;
    let admin = Someone::administrator();
    world.create(&admin, None, "Sales").await;
    let same = TreeRequest::Create {
        parent: None,
        name: "SALES".to_owned(),
    };
    assert_eq!(code(world.act(&admin, same).await), "CYX_LIB_NAME_TAKEN");
    let folder = world.create(&admin, None, "Other").await;
    let on = world.on(&folder).await;
    let into_itself = TreeRequest::Move {
        folder: folder.clone(),
        on,
        parent: Some(folder),
    };
    assert_eq!(
        code(world.act(&admin, into_itself).await),
        "CYX_LIB_FOLDER_CYCLE"
    );
}
