//! The personal folder (ROL-10.1 to ROL-10.5; test cases 7 to 12 of roles-and-permissions).

use std::time::Duration;

use ceyx_configuration::Duration as Keep;
use ceyx_contracts::generated::Date;
use ceyx_roles::Role;
use ceyx_storage::tree::FolderKind;

use super::{LEVELS, Someone, World, code};
use crate::folder::{
    NewOwner, TreeRequest, personal_folder_id, personal_folder_id_in, personal_folder_name,
    unused_personal_folders,
};

#[tokio::test]
async fn rol_10_1_case_7_read_as_empty_until_the_first_act_stores_it() {
    let world = World::new().await;
    let author = Someone::author("ana", &["bi-authors"]);
    let own = personal_folder_id(&author.owner()).unwrap();
    let read = world.read(&author, &own).await.unwrap();
    assert_eq!(read.kind.as_str(), "personal");
    assert_eq!(world.steps("folders"), 0);
    let inside = world.create(&author, Some(&own), "Drafts").await;
    assert_eq!(world.steps("folders"), 1);
    let tree = world.tree().await;
    assert!(matches!(
        tree.folder(&own).unwrap().kind,
        FolderKind::Personal { .. }
    ));
    assert_eq!(tree.folder(&inside).unwrap().parent.as_ref(), Some(&own));
    assert_eq!(
        world.read(&author, &own).await.unwrap().identity,
        read.identity
    );
    let reader = Someone::reader("rui", &["bi-readers"]);
    let theirs = personal_folder_id(&reader.owner()).unwrap();
    assert_eq!(
        code(world.read(&reader, &theirs).await),
        "CYX_LIB_NOT_FOUND"
    );
}

#[tokio::test]
async fn rol_10_2_case_8_personal_folders_take_part_in_no_name_comparison() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let (first, second) = (
        Someone::author("ana", &["bi-authors"]),
        Someone::author("eva", &["bi-authors"]),
    );
    for author in [&first, &second] {
        let own = personal_folder_id(&author.owner()).unwrap();
        world.create(author, Some(&own), "Drafts").await;
    }
    world.create(&admin, None, "Ana").await;
    let at_the_top = world
        .tree()
        .await
        .folders()
        .filter(|folder| folder.parent.is_none())
        .count();
    assert_eq!(at_the_top, 3);
    let owner = first.owner();
    assert_eq!(personal_folder_name(Some("Ana"), &owner), "Ana");
    assert_eq!(personal_folder_name(None, &owner), "ana");
    assert_eq!(
        personal_folder_name(Some(&"x".repeat(250)), &owner)
            .chars()
            .count(),
        200
    );
}

#[tokio::test]
async fn rol_10_3_case_9_the_personal_folder_is_the_first_level() {
    let world = World::new().await;
    let author = Someone::author("ana", &["bi-authors"]);
    let mut parent = personal_folder_id(&author.owner()).unwrap();
    for level in 2..=LEVELS {
        parent = world
            .create(&author, Some(&parent), &format!("Level {level}"))
            .await;
    }
    let eighth = TreeRequest::Create {
        parent: Some(parent),
        name: "Too deep".to_owned(),
    };
    assert_eq!(code(world.act(&author, eighth).await), "CYX_LIB_DEPTH");
}

#[tokio::test]
async fn rol_10_4_case_10_unused_when_the_last_act_is_older_than_the_keeping_time() {
    let world = World::new().await;
    let (old, recent) = (
        Someone::author("ana", &["bi-authors"]),
        Someone::author("eva", &["bi-authors"]),
    );
    world
        .create(&old, Some(&personal_folder_id(&old.owner()).unwrap()), "A")
        .await;
    world.clock.advance(Duration::from_hours(2 * 24));
    world
        .create(
            &recent,
            Some(&personal_folder_id(&recent.owner()).unwrap()),
            "B",
        )
        .await;
    world.clock.advance(Duration::from_hours(89 * 24));
    let keep = Keep::parse("90d").unwrap();
    let unused = unused_personal_folders(
        &world.tree().await,
        ceyx_clock_and_randomness::Clock::wall_time(world.clock),
        &keep,
    )
    .unwrap();
    let ids: Vec<_> = unused.iter().map(|folder| folder.id.clone()).collect();
    assert_eq!(ids, [personal_folder_id(&old.owner()).unwrap()]);
    assert_eq!(unused[0].last_used_on, Date::parse("2026-12-18").unwrap());
}

#[tokio::test]
async fn rol_10_5_case_11_reassigning_onto_a_taken_name_or_to_a_reader() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let (old, new) = (
        Someone::author("ana", &["bi-authors"]),
        Someone::author("eva", &["bi-authors"]),
    );
    let old_id = personal_folder_id(&old.owner()).unwrap();
    world.create(&old, Some(&old_id), "Drafts").await;
    let new_id = personal_folder_id(&new.owner()).unwrap();
    world.create(&new, Some(&new_id), "Ana").await;
    let on = world.on(&old_id).await;
    let to = |role| NewOwner {
        owner: new.owner(),
        name: Some("Eva".to_owned()),
        role,
    };
    let taken = TreeRequest::Reassign {
        folder: old_id.clone(),
        on: on.clone(),
        to: to(Role::Author),
    };
    assert_eq!(code(world.act(&admin, taken).await), "CYX_LIB_NAME_TAKEN");
    let reader = TreeRequest::Reassign {
        folder: old_id.clone(),
        on: on.clone(),
        to: to(Role::Reader),
    };
    assert_eq!(code(world.act(&admin, reader).await), "CYX_LIB_NOT_ALLOWED");
    let by_author = TreeRequest::Reassign {
        folder: old_id,
        on,
        to: to(Role::Author),
    };
    assert_eq!(code(world.act(&new, by_author).await), "CYX_LIB_NOT_FOUND");
}

#[tokio::test]
async fn rol_10_5_case_12_reassigning_stores_the_new_personal_folder_in_one_act() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let (old, new) = (
        Someone::author("ana", &["bi-authors"]),
        Someone::author("eva", &["bi-authors"]),
    );
    let old_id = personal_folder_id(&old.owner()).unwrap();
    let drafts = world.create(&old, Some(&old_id), "Drafts").await;
    let steps = world.steps("folders");
    let on = world.on(&old_id).await;
    let to = NewOwner {
        owner: new.owner(),
        name: Some("Eva".to_owned()),
        role: Role::Author,
    };
    world
        .act(
            &admin,
            TreeRequest::Reassign {
                folder: old_id.clone(),
                on,
                to,
            },
        )
        .await
        .unwrap();
    assert_eq!(world.steps("folders"), steps + 1);
    let tree = world.tree().await;
    let new_id = personal_folder_id(&new.owner()).unwrap();
    assert_eq!(tree.folder(&new_id).unwrap().name, "Eva");
    let moved = tree.folder(&old_id).unwrap();
    assert_eq!(
        (moved.name.as_str(), moved.parent.as_ref()),
        ("Ana", Some(&new_id))
    );
    assert_eq!(moved.kind, FolderKind::Shared);
    assert_eq!(tree.folder(&drafts).unwrap().parent.as_ref(), Some(&old_id));
    assert!(world.read(&new, &drafts).await.is_ok());
    let again = personal_folder_id_in(&tree, &old.owner()).unwrap();
    assert_eq!(again.as_str(), format!("{}_1", &old_id.as_str()[..60]));
    world.create(&old, Some(&again), "New drafts").await;
    let tree = world.tree().await;
    assert!(matches!(
        tree.folder(&again).unwrap().kind,
        FolderKind::Personal { .. }
    ));
    assert_eq!(personal_folder_id_in(&tree, &old.owner()).unwrap(), again);
}
