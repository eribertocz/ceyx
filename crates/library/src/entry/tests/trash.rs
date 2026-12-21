//! Entries in the trash bin: deleted alone or with their folder, and recovered (CON-16.8,
//! CON-17.7, CON-66, ROL-5.4, ROL-8.1, ROL-10.6; test cases 10, 15 and 17 of
//! library-requests and 13 of roles-and-permissions).

use ceyx_roles::Level;

use super::{act, dashboard, folder, id, read, seed};
use crate::entry::EntryChange;
use crate::folder::tests::{Someone, World, code};
use crate::folder::{TreeRequest, personal_folder_id_in};

#[tokio::test]
async fn con_16_8_rol_5_4_case_10_an_entry_in_the_trash_bin_is_not_found_by_readers() {
    let world = World::new().await;
    let sales = folder(
        &world,
        "Sales",
        &[("sales", Level::Manage), ("bi-readers", Level::View)],
    )
    .await;
    let manager = Someone::author("ana", &["sales"]);
    let reader = Someone::reader("rui", &["bi-readers"]);
    seed(&world, &dashboard("d_a", "Margin", &sales, &manager)).await;
    assert!(read(&world, &reader, &id("d_a")).await.is_ok());
    let deleted = act(&world, &manager, &id("d_a"), EntryChange::Delete)
        .await
        .unwrap();
    let trash = deleted.trash.unwrap();
    assert_eq!((trash.from, trash.with), (sales.clone(), None));
    assert_eq!(trash.since.as_str(), "2026-12-18T09:00:00.000Z");
    assert_eq!(trash.until.as_str(), "2027-01-17T09:00:00.000Z");
    let names: Vec<&str> = deleted.may.iter().map(|action| action.as_str()).collect();
    assert_eq!(names, ["delete"]);
    assert_eq!(
        code(read(&world, &reader, &id("d_a")).await),
        "CYX_LIB_NOT_FOUND"
    );
    let recovered = act(&world, &manager, &id("d_a"), EntryChange::Recover)
        .await
        .unwrap();
    assert_eq!((recovered.trash, recovered.folder), (None, Some(sales)));
    assert!(read(&world, &reader, &id("d_a")).await.is_ok());
}

#[tokio::test]
async fn con_17_7_con_66_1_case_15_a_folder_deleted_sends_its_entries_with_it() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let company = folder(&world, "Company", &[]).await;
    let east = world.create(&admin, Some(&company), "East").await;
    seed(&world, &dashboard("d_a", "Margin", &company, &admin)).await;
    seed(&world, &dashboard("d_b", "Sales", &east, &admin)).await;
    seed(&world, &dashboard("d_c", "Old", &company, &admin)).await;
    let alone = act(&world, &admin, &id("d_c"), EntryChange::Delete)
        .await
        .unwrap();
    let steps = world.steps("folders");
    let on = world.on(&company).await;
    world
        .act(
            &admin,
            TreeRequest::Delete {
                folder: company.clone(),
                on,
            },
        )
        .await
        .unwrap();
    assert_eq!(world.steps("folders"), steps + 1);
    let margin = read(&world, &admin, &id("d_a"))
        .await
        .unwrap()
        .trash
        .unwrap();
    assert_eq!(
        (margin.from, margin.with),
        (company.clone(), Some(company.clone()))
    );
    let inner = read(&world, &admin, &id("d_b"))
        .await
        .unwrap()
        .trash
        .unwrap();
    assert_eq!((inner.from, inner.with), (east, Some(company.clone())));
    let old = read(&world, &admin, &id("d_c"))
        .await
        .unwrap()
        .trash
        .unwrap();
    assert_eq!(Some(old), alone.trash);
}

#[tokio::test]
async fn con_66_2_con_66_3_case_17_an_entry_recovered_alone_goes_to_the_personal_folder() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let company = folder(&world, "Company", &[]).await;
    seed(&world, &dashboard("d_a", "Margin", &company, &admin)).await;
    seed(&world, &dashboard("d_b", "Sales", &company, &admin)).await;
    let on = world.on(&company).await;
    world
        .act(
            &admin,
            TreeRequest::Delete {
                folder: company.clone(),
                on,
            },
        )
        .await
        .unwrap();
    let recovered = act(&world, &admin, &id("d_a"), EntryChange::Recover)
        .await
        .unwrap();
    let own = personal_folder_id_in(&world.tree().await, &admin.owner()).unwrap();
    assert_eq!((recovered.folder, recovered.trash), (Some(own), None));
    let on = world.on(&company).await;
    world
        .act(
            &admin,
            TreeRequest::Recover {
                folder: company.clone(),
                on,
            },
        )
        .await
        .unwrap();
    let back = read(&world, &admin, &id("d_b")).await.unwrap();
    assert_eq!((back.folder, back.trash), (Some(company), None));
}

/// Sends the personal folder of `who`, forgotten, to the trash bin (ROL-10.6).
async fn forget(world: &World, who: &Someone) -> Option<ceyx_contracts::document::Identifier> {
    let time = crate::trash::trash_time(
        world.writer.clock.wall_time(),
        std::time::Duration::from_hours(24),
        Someone::administrator().owner(),
    )
    .unwrap();
    let forgotten = ceyx_storage::person::ForgottenFolder {
        forms: &crate::folder::tests::Lowercase,
        condemned: &crate::folder::tests::NoneCondemned,
        levels: crate::folder::tests::LEVELS,
        time: &time,
    };
    ceyx_storage::person::trash_personal_folder(
        world.writer,
        &who.owner(),
        forgotten,
        &crate::folder::tests::personal::Unrecorded,
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn rol_10_6_rol_8_1_case_13_a_forgotten_owner_takes_only_the_personal_folder_away() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[("sales", Level::Edit)]).await;
    let author = Someone::author("ana", &["sales"]);
    let own = crate::folder::personal_folder_id(&author.owner()).unwrap();
    seed(&world, &dashboard("d_shared", "Margin", &sales, &author)).await;
    seed(&world, &dashboard("d_own", "Draft", &sales, &author)).await;
    act(
        &world,
        &author,
        &id("d_own"),
        EntryChange::Move {
            folder: own.clone(),
        },
    )
    .await
    .unwrap();
    let sent = forget(&world, &author).await;
    assert_eq!(sent, Some(own.clone()));
    let admin = Someone::administrator();
    let trashed = read(&world, &admin, &id("d_own"))
        .await
        .unwrap()
        .trash
        .unwrap();
    assert_eq!(trashed.with, Some(own));
    let colleague = Someone::author("eva", &["sales"]);
    assert!(
        read(&world, &colleague, &id("d_shared"))
            .await
            .unwrap()
            .trash
            .is_none()
    );
}

#[tokio::test]
async fn rol_9_5_case_5_who_may_recover_an_entry_whose_folder_is_gone() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let top = folder(&world, "Company", &[("sales", Level::Manage)]).await;
    let sales = world.create(&admin, Some(&top), "Sales").await;
    let manager = Someone::author("ana", &["sales"]);
    let other = Someone::author("eva", &["sales"]);
    seed(&world, &dashboard("d_a", "Margin", &sales, &manager)).await;
    act(&world, &manager, &id("d_a"), EntryChange::Delete)
        .await
        .unwrap();
    let on = world.on(&sales).await;
    world
        .act(&admin, TreeRequest::Delete { folder: sales, on })
        .await
        .unwrap();
    let names = |entry: &ceyx_contracts::generated::EntryDocument| -> Vec<String> {
        entry
            .may
            .iter()
            .map(|action| action.as_str().to_owned())
            .collect()
    };
    let by_deleter = read(&world, &manager, &id("d_a")).await.unwrap();
    assert_eq!(names(&by_deleter), ["delete"]);
    assert_eq!(
        code(read(&world, &other, &id("d_a")).await),
        "CYX_LIB_NOT_FOUND"
    );
    let by_admin = read(&world, &admin, &id("d_a")).await.unwrap();
    assert_eq!(names(&by_admin), ["delete"]);
}
