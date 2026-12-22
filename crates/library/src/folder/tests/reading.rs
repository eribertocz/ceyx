//! A folder as each person receives it, and its `id` and identity (CON-17.5, CON-17.6,
//! CON-17.8, ROL-9.6; test case 6 of roles-and-permissions).

use std::sync::Arc;

use super::{Someone, World, code};
use crate::folder::read_tree_again;
use crate::folder::{folder_identity, new_shared_folder_id, personal_folder_id};

#[tokio::test]
async fn con_17_5_rol_9_6_case_6_another_persons_personal_folder() {
    let world = World::new().await;
    let author = Someone::author("ana", &["bi-authors"]);
    let own = personal_folder_id(&author.owner()).unwrap();
    let inside = world.create(&author, Some(&own), "Drafts").await;
    let admin = Someone::administrator();
    let seen = world.read(&admin, &own).await.unwrap();
    assert_eq!(
        seen.may
            .iter()
            .map(|action| action.as_str())
            .collect::<Vec<_>>(),
        ["library_admin"]
    );
    assert!(seen.grants.is_none() && seen.effective.is_none());
    assert_eq!(seen.owner.unwrap().subject, "ana");
    assert_eq!(code(world.read(&admin, &inside).await), "CYX_LIB_NOT_FOUND");
    let other = Someone::author("eva", &["bi-authors"]);
    assert_eq!(code(world.read(&other, &own).await), "CYX_LIB_NOT_FOUND");
    let mine = world.read(&author, &own).await.unwrap();
    let names: Vec<&str> = mine.may.iter().map(|action| action.as_str()).collect();
    assert_eq!(names, ["view", "create", "organize", "delete", "folders"]);
}

#[tokio::test]
async fn con_17_8_the_id_of_a_personal_and_of_a_shared_folder() {
    let world = World::new().await;
    let author = Someone::author("ana", &["bi-authors"]);
    let id = personal_folder_id(&author.owner()).unwrap();
    assert_eq!(id, personal_folder_id(&author.owner()).unwrap());
    assert!(id.as_str().starts_with("p_") && id.as_str().len() == 64);
    assert_ne!(
        id,
        personal_folder_id(&Someone::author("eva", &[]).owner()).unwrap()
    );
    let randomness = ceyx_clock_and_randomness::ScriptedRandomness::new(vec![7; 64]);
    let shared = new_shared_folder_id(world.clock, &randomness).unwrap();
    assert!(shared.as_str().starts_with("f_") && shared.as_str().len() == 34);
    let digits = &shared.as_str()[2..];
    assert!(
        digits
            .chars()
            .all(|digit| digit.is_ascii_hexdigit() && !digit.is_ascii_uppercase())
    );
}

#[tokio::test]
async fn con_17_8_eng_4_1_the_identity_is_the_same_for_every_reader_and_changes_with_the_folder() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let folder = world.create(&admin, None, "Sales").await;
    super::grants::grant(&world, &folder, &[("sales", ceyx_roles::Level::View)]).await;
    let reader = Someone::author("ana", &["sales"]);
    let (by_admin, by_reader) = (
        world.read(&admin, &folder).await.unwrap(),
        world.read(&reader, &folder).await.unwrap(),
    );
    assert_eq!(by_admin.identity, by_reader.identity);
    let tree = world.tree().await;
    let stored = tree.folder(&folder).unwrap();
    let grants = [ceyx_roles::Grant {
        group: "sales".to_owned(),
        level: ceyx_roles::Level::View,
    }];
    assert_eq!(folder_identity(stored, &grants).unwrap(), by_admin.identity);
    assert_ne!(folder_identity(stored, &[]).unwrap(), by_admin.identity);
    assert_eq!(
        code(
            world
                .read(
                    &reader,
                    &new_shared_folder_id(
                        world.clock,
                        &ceyx_clock_and_randomness::ScriptedRandomness::new(vec![1; 64])
                    )
                    .unwrap()
                )
                .await
        ),
        "CYX_LIB_NOT_FOUND"
    );
}

#[tokio::test]
async fn sto_5_4_a_tree_read_again_is_the_one_storage_holds_now() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let empty = Arc::new(world.tree().await);
    world.create(&admin, None, "Sales").await;

    let first = read_tree_again(world.reading(), &empty).await.unwrap();
    assert_eq!(*first, world.tree().await);
    let same = read_tree_again(world.reading(), &first).await.unwrap();
    assert!(Arc::ptr_eq(&same, &first), "no step follows: the same tree");

    world.create(&admin, None, "Finance").await;
    let changed = read_tree_again(world.reading(), &first).await.unwrap();
    assert_eq!(*changed, world.tree().await);
    assert_eq!(changed.folders().count(), 2);
}
