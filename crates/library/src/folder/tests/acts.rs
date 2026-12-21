//! The acts on the structure of folders (CON-17.9, CON-17.10; test cases 13, 14 and 31 of
//! library-and-access, 3 and 4 of roles-and-permissions).

use super::{LEVELS, Someone, World, code};
use crate::folder::TreeRequest;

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
    assert_eq!(world.act(&admin, renamed).await.unwrap(), sales.clone());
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
    };
    assert_eq!(world.act(&author, delete).await.unwrap(), sales.clone());
    assert!(world.tree().await.folder(&sales).unwrap().in_trash());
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
async fn con_17_7_a_folder_with_content_goes_to_the_trash_bin_in_one_act() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let top = world.create(&admin, None, "Company").await;
    let sales = world.create(&admin, Some(&top), "Sales").await;
    let steps = world.steps("folders");
    let on = world.on(&top).await;
    let delete = TreeRequest::Delete {
        folder: top.clone(),
        on,
    };
    assert_eq!(world.act(&admin, delete).await.unwrap(), top);
    assert_eq!(world.steps("folders"), steps + 1);
    let deleted = world.read(&admin, &top).await.unwrap();
    let trash = deleted.trash.unwrap();
    assert_eq!((trash.from, trash.with), (None, None));
    assert_eq!(deleted.may.len(), 1);
    assert_eq!(code(world.read(&admin, &sales).await), "CYX_LIB_NOT_FOUND");
    let inner = world
        .tree()
        .await
        .folder(&sales)
        .unwrap()
        .trash
        .clone()
        .unwrap();
    assert_eq!(inner.with, Some(top.clone()));
    assert_eq!(inner.from, Some(top));
}

#[tokio::test]
async fn con_66_2_a_folder_in_the_trash_bin_takes_no_act_but_its_recovery() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let top = world.create(&admin, None, "Company").await;
    let sales = world.create(&admin, Some(&top), "Sales").await;
    let on = world.on(&sales).await;
    world
        .act(
            &admin,
            TreeRequest::Delete {
                folder: sales.clone(),
                on,
            },
        )
        .await
        .unwrap();
    let on = world.on(&sales).await;
    let rename = TreeRequest::Rename {
        folder: sales.clone(),
        on: on.clone(),
        name: "Other".to_owned(),
    };
    assert_eq!(code(world.act(&admin, rename).await), "CYX_LIB_WRONG_STATE");
    let inside = TreeRequest::Create {
        parent: Some(sales.clone()),
        name: "Inside".to_owned(),
    };
    assert_eq!(code(world.act(&admin, inside).await), "CYX_LIB_NOT_FOUND");
    let reader = Someone::reader("reader", &["sales"]);
    assert_eq!(code(world.read(&reader, &sales).await), "CYX_LIB_NOT_FOUND");
    let recover = TreeRequest::Recover {
        folder: sales.clone(),
        on,
    };
    assert_eq!(world.act(&admin, recover).await.unwrap(), sales);
    let back = world.read(&admin, &sales).await.unwrap();
    assert_eq!((back.trash, back.parent), (None, Some(top)));
}

#[tokio::test]
async fn con_66_3_a_folder_recovered_returns_with_its_folders_or_not_at_all() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let top = world.create(&admin, None, "Company").await;
    let sales = world.create(&admin, Some(&top), "Sales").await;
    let east = world.create(&admin, Some(&sales), "East").await;
    let on = world.on(&sales).await;
    world
        .act(
            &admin,
            TreeRequest::Delete {
                folder: sales.clone(),
                on,
            },
        )
        .await
        .unwrap();
    let alone = TreeRequest::Recover {
        folder: east.clone(),
        on: world.on(&top).await,
    };
    assert_eq!(code(world.act(&admin, alone).await), "CYX_LIB_NOT_FOUND");
    let taken = world.create(&admin, Some(&top), "SALES").await;
    let steps = world.steps("folders");
    let on = world.on(&sales).await;
    let recover = TreeRequest::Recover {
        folder: sales.clone(),
        on: on.clone(),
    };
    assert_eq!(code(world.act(&admin, recover).await), "CYX_LIB_NAME_TAKEN");
    assert_eq!(world.steps("folders"), steps);
    let on_taken = world.on(&taken).await;
    world
        .act(
            &admin,
            TreeRequest::Rename {
                folder: taken,
                on: on_taken,
                name: "North".to_owned(),
            },
        )
        .await
        .unwrap();
    let recover = TreeRequest::Recover {
        folder: sales.clone(),
        on,
    };
    world.act(&admin, recover).await.unwrap();
    let tree = world.tree().await;
    assert_eq!(tree.folder(&east).unwrap().parent, Some(sales));
    assert!(!tree.folder(&east).unwrap().in_trash());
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

#[tokio::test]
async fn con_66_2_con_17_10_acts_refused_on_a_folder_in_the_trash_bin_and_on_a_kind_it_has_not() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let sales = world.create(&admin, None, "Sales").await;
    let on = world.on(&sales).await;
    let delete = TreeRequest::Delete {
        folder: sales.clone(),
        on: on.clone(),
    };
    world.act(&admin, delete).await.unwrap();
    let stale = TreeRequest::Rename {
        folder: sales.clone(),
        on: on.clone(),
        name: "Revenue".to_owned(),
    };
    assert_eq!(
        code(world.act(&admin, stale).await),
        "CYX_LIB_STATE_CHANGED"
    );
    let stranger = Someone::author("ana", &["finance"]);
    let hidden = TreeRequest::Rename {
        folder: sales,
        on,
        name: "Revenue".to_owned(),
    };
    assert_eq!(
        code(world.act(&stranger, hidden).await),
        "CYX_LIB_NOT_FOUND"
    );
    let finance = world.create(&admin, None, "Finance").await;
    let reassign = TreeRequest::Reassign {
        folder: finance.clone(),
        on: world.on(&finance).await,
        to: crate::folder::NewOwner {
            owner: stranger.owner(),
            name: None,
            role: ceyx_roles::Role::Author,
        },
    };
    assert_eq!(
        code(world.act(&admin, reassign).await),
        "CYX_LIB_NOT_ALLOWED"
    );
    let theirs = crate::folder::personal_folder_id(&stranger.owner()).unwrap();
    let inside = TreeRequest::Create {
        parent: Some(theirs),
        name: "Drafts".to_owned(),
    };
    assert_eq!(code(world.act(&admin, inside).await), "CYX_LIB_NOT_FOUND");
}

#[tokio::test]
async fn con_66_3_a_folder_whose_former_parent_is_in_the_trash_bin_is_recovered_at_the_top() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let company = world.create(&admin, None, "Company").await;
    let sales = world.create(&admin, Some(&company), "Sales").await;
    let delete_sales = TreeRequest::Delete {
        folder: sales.clone(),
        on: world.on(&sales).await,
    };
    world.act(&admin, delete_sales).await.unwrap();
    let in_trash = world.on(&sales).await;
    let delete_company = TreeRequest::Delete {
        folder: company.clone(),
        on: world.on(&company).await,
    };
    world.act(&admin, delete_company).await.unwrap();
    let stale = TreeRequest::Recover {
        folder: company.clone(),
        on: in_trash.clone(),
    };
    assert_eq!(
        code(world.act(&admin, stale).await),
        "CYX_LIB_STATE_CHANGED"
    );
    let recover = TreeRequest::Recover {
        folder: sales.clone(),
        on: world.on(&sales).await,
    };
    world.act(&admin, recover).await.unwrap();
    let recovered = world.read(&admin, &sales).await.unwrap();
    assert!(recovered.parent.is_none() && recovered.trash.is_none());
    let stranger = Someone::author("ana", &["finance"]);
    let hidden = TreeRequest::Recover {
        folder: company.clone(),
        on: world.on(&company).await,
    };
    assert_eq!(
        code(world.act(&stranger, hidden).await),
        "CYX_LIB_NOT_FOUND"
    );
}
