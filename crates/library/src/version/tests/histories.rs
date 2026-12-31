//! The history of an entry (CON-68, ROL-5.2; cases 25 and 26 of library-requests).

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::generated::{EntryVersionDocument, write_entry_version};
use ceyx_roles::Level;

use super::super::{VersionAct, read_history};
use super::{act, author, imported, publish, redraft};
use crate::entry::EntryChange;
use crate::entry::tests::{act as entry_act, folder};
use crate::folder::tests::{Someone, World, code};

/// The history of `entry` as a reader receives it.
async fn versions(
    world: &World,
    entry: &ceyx_contracts::document::Identifier,
) -> Vec<EntryVersionDocument> {
    let reader = Someone::reader("rui", &["bi-readers"]);
    read_history(world.reading(), &reader.viewer(), entry)
        .await
        .unwrap()
}

/// The number and the note of each version, newest first.
fn numbered(versions: &[EntryVersionDocument]) -> Vec<(i64, Option<&str>)> {
    let versions = versions.iter();
    versions
        .map(|version| (version.number.get(), version.note.as_deref()))
        .collect()
}

#[tokio::test]
async fn con_68_1_con_68_2_con_68_4_rol_5_2_case_25_only_what_was_published_is_a_version() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    assert_eq!(versions(&world, &entry).await, []);
    let admin = Someone::administrator();
    let rename = EntryChange::Rename {
        name: "Margin".to_owned(),
        description: None,
    };
    entry_act(&world, &admin, &entry, rename).await.unwrap();
    let first = publish(&world, &entry, "One").await.published.unwrap();
    entry_act(&world, &admin, &entry, EntryChange::Endorse)
        .await
        .unwrap();
    redraft(&world, &entry, "Sales 2027").await;
    world.clock.advance(std::time::Duration::from_mins(1));
    let second = publish(&world, &entry, "").await.published.unwrap();
    let board = folder(&world, "Board", &[("bi-readers", Level::View)]).await;
    let moved = EntryChange::Move { folder: board };
    entry_act(&world, &admin, &entry, moved).await.unwrap();
    let history = versions(&world, &entry).await;
    assert_eq!(numbered(&history), [(2, None), (1, Some("One"))]);
    for (version, published) in history.iter().zip([&second, &first]) {
        assert_eq!(version.identity, published.identity);
        assert_eq!(version.at, published.at);
        assert_eq!(version.by.subject, "ana");
        assert!(version.summary.is_none());
        let bytes = canonical_bytes(&write_entry_version(version));
        assert!(bytes.len() < 16_384, "CON-68.4");
    }
}

#[tokio::test]
async fn con_68_3_case_26_a_version_published_again_is_a_new_item_of_the_same_identity() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let first = publish(&world, &entry, "One")
        .await
        .published
        .unwrap()
        .identity;
    redraft(&world, &entry, "Sales 2027").await;
    publish(&world, &entry, "Two").await;
    let before = versions(&world, &entry).await;
    let restore = VersionAct::Restore {
        version: first.clone(),
    };
    let eva = Someone::author("eva", &["sales"]);
    act(&world, &eva, &entry, restore).await.unwrap();
    assert_eq!(
        versions(&world, &entry).await,
        before,
        "a restore is no version"
    );
    world.clock.advance(std::time::Duration::from_mins(1));
    let again = super::publishing(&world, &entry, "Back").await;
    act(&world, &eva, &entry, again).await.unwrap();
    let history = versions(&world, &entry).await;
    let expected = [(3, Some("Back")), (2, Some("Two")), (1, Some("One"))];
    assert_eq!(numbered(&history), expected);
    assert_eq!(
        (&history[0].identity, &history[2].identity),
        (&first, &first)
    );
    assert_ne!(history[0].at, history[2].at);
    assert_eq!(
        (
            history[0].by.subject.as_str(),
            history[2].by.subject.as_str()
        ),
        ("eva", "ana")
    );
    assert_eq!(history[1..], before, "the history is never rewritten");
}

#[tokio::test]
async fn con_68_1_the_history_is_of_whoever_may_view_the_entry() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    publish(&world, &entry, "One").await;
    let stranger = Someone::reader("eva", &["finance"]);
    let read = |who: Someone| {
        let (reading, entry) = (world.reading(), entry.clone());
        async move { read_history(reading, &who.viewer(), &entry).await }
    };
    assert_eq!(code(read(stranger).await), "CYX_LIB_NOT_FOUND");
    assert_eq!(read(author()).await.unwrap().len(), 1);
    let admin = Someone::administrator();
    entry_act(&world, &admin, &entry, EntryChange::Delete)
        .await
        .unwrap();
    let reader = Someone::reader("rui", &["bi-readers"]);
    assert_eq!(code(read(reader).await), "CYX_LIB_NOT_FOUND");
    assert_eq!(
        code(read(admin).await),
        "CYX_LIB_NOT_ALLOWED",
        "the trash bin is only recovered"
    );
}
