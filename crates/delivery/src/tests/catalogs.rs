//! The catalogs kept in memory (PRF-3.7, CON-35.2).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, WallTime};
use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_roles::Person;
use ceyx_text::collation::InterfaceLanguage;

use super::item;
use crate::{
    AskCatalog, CATALOG_BYTES, CATALOG_RECHECK, Catalog, CatalogFuture, CatalogOfPerson,
    HeldCatalogs,
};
use ceyx_accipiter_client::{CatalogIdentity, PermissionScope};

/// The permissions of each person, the calls made and what each call does before it answers.
#[derive(Default)]
struct Source {
    /// The number of items of the catalog of each person, and the fingerprint of their permissions,
    /// if any; a person without an entry has no catalog.
    people: Mutex<BTreeMap<String, (usize, Option<String>)>>,
    /// The person of each call, and whether a catalog kept was given with it.
    calls: Mutex<Vec<(String, bool)>>,
    /// Lets each call answer, when there is one.
    gate: Mutex<Option<Arc<tokio::sync::Semaphore>>>,
    /// Whether every call fails.
    fails: Mutex<bool>,
}

impl Source {
    /// Gives `subject` a catalog of `items` items with the permissions `fingerprint`.
    fn give(&self, subject: &str, items: usize, fingerprint: Option<&str>) {
        let permissions = (items, fingerprint.map(str::to_owned));
        self.people
            .lock()
            .unwrap()
            .insert(subject.to_owned(), permissions);
    }

    /// How many calls were made.
    fn count(&self) -> usize {
        self.calls.lock().unwrap().len()
    }
}

impl AskCatalog for Source {
    fn ask<'a>(
        &'a self,
        person: &'a Person,
        _: InterfaceLanguage,
        held: Option<Arc<Catalog>>,
    ) -> CatalogFuture<'a> {
        let subject = person.subject.clone();
        self.calls
            .lock()
            .unwrap()
            .push((subject.clone(), held.is_some()));
        let permissions = self.people.lock().unwrap().get(&subject).cloned();
        let gate = self.gate.lock().unwrap().clone();
        let fails = *self.fails.lock().unwrap();
        Box::pin(async move {
            if let Some(gate) = gate {
                gate.acquire().await.unwrap().forget();
            }
            if fails {
                return Err(Failure::new(ErrorCode::INTERNAL));
            }
            Ok(permissions.map(|(items, fingerprint)| {
                Arc::new(Catalog {
                    identity: CatalogIdentity {
                        version: format!("acc-cat1:{items}"),
                        permissions: fingerprint
                            .map_or(PermissionScope::PersonOnly, PermissionScope::Fingerprint),
                    },
                    items: (0..items)
                        .map(|at| item(&format!("sales.field_{at:04}")))
                        .collect(),
                    as_read: Node::Object(Vec::new()),
                })
            }))
        })
    }
}

/// The catalogs of a test, their source and their clock.
struct World {
    /// The catalogs.
    held: Arc<HeldCatalogs>,
    /// The source.
    source: Arc<Source>,
    /// The clock.
    clock: Arc<ManualClock>,
}

impl World {
    /// The catalogs kept in at most `most` bytes.
    fn new(most: usize) -> Self {
        let source = Arc::new(Source::default());
        let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
        let held = HeldCatalogs::new(source.clone(), clock.clone(), most, CATALOG_RECHECK);
        Self {
            held: Arc::new(held),
            source,
            clock,
        }
    }

    /// The number of items of the catalog of `subject`, `None` without one.
    async fn items(&self, subject: &str) -> Option<usize> {
        let catalog = self.catalog(subject, InterfaceLanguage::English).await;
        catalog.map(|catalog| catalog.items.len())
    }

    /// The catalog of `subject` in `language`.
    async fn catalog(&self, subject: &str, language: InterfaceLanguage) -> Option<Arc<Catalog>> {
        self.held.catalog(&person(subject), language).await.unwrap()
    }
}

/// The person `subject`.
fn person(subject: &str) -> Person {
    Person {
        issuer: "https://id.example.test".to_owned(),
        subject: subject.to_owned(),
    }
}

#[tokio::test]
async fn prf_3_7_case_12_a_catalog_held_is_not_asked_again_for_five_minutes() {
    let world = World::new(CATALOG_BYTES);
    world.source.give("ana", 3, None);
    assert_eq!(world.items("ana").await, Some(3));
    world
        .clock
        .advance(CATALOG_RECHECK.saturating_sub(Duration::from_millis(1)));
    assert_eq!(world.items("ana").await, Some(3));
    assert_eq!(world.source.count(), 1);
    world.clock.advance(Duration::from_millis(1));
    assert_eq!(world.items("ana").await, Some(3));
    let calls = world.source.calls.lock().unwrap().clone();
    let expected = [("ana".to_owned(), false), ("ana".to_owned(), true)];
    assert_eq!(
        calls, expected,
        "the one kept is given, to be asked by its identity"
    );
}

#[tokio::test]
async fn prf_3_7_people_of_the_same_permissions_share_a_catalog_and_the_others_do_not() {
    let world = World::new(CATALOG_BYTES);
    for (subject, fingerprint) in [
        ("ana", Some("team")),
        ("eva", Some("team")),
        ("rui", None),
        ("bea", None),
    ] {
        world.source.give(subject, 3, fingerprint);
    }
    let english = InterfaceLanguage::English;
    let ana = world.catalog("ana", english).await.unwrap();
    let eva = world.catalog("eva", english).await.unwrap();
    assert!(Arc::ptr_eq(&ana, &eva));
    let rui = world.catalog("rui", english).await.unwrap();
    let bea = world.catalog("bea", english).await.unwrap();
    assert!(!Arc::ptr_eq(&rui, &bea));
    let spanish = world
        .catalog("ana", InterfaceLanguage::Spanish)
        .await
        .unwrap();
    assert!(
        !Arc::ptr_eq(&ana, &spanish),
        "its labels are in another language"
    );
}

#[tokio::test]
async fn prf_3_7_the_catalogs_of_1000_people_stay_within_the_bound() {
    let most = 8 << 20;
    let world = World::new(most);
    for number in 0..1_000 {
        let subject = format!("person_{number:04}");
        world.source.give(&subject, 100, None);
        assert_eq!(world.items(&subject).await, Some(100));
        assert!(
            world.held.bytes() <= most,
            "{number}: {}",
            world.held.bytes()
        );
    }
    assert!(world.held.bytes() > most / 2, "{}", world.held.bytes());
    assert_eq!(world.source.count(), 1_000);
    // The one used last is held; the first, used least recently, is asked for again.
    assert_eq!(world.items("person_0999").await, Some(100));
    assert_eq!(world.source.count(), 1_000);
    assert_eq!(world.items("person_0000").await, Some(100));
    assert_eq!(world.source.count(), 1_001);
}

#[tokio::test]
async fn prf_3_7_the_catalogs_of_1000_people_fit_the_default_bound() {
    let world = World::new(CATALOG_BYTES);
    for number in 0..1_000 {
        let subject = format!("person_{number:04}");
        world.source.give(&subject, 500, None);
        world.items(&subject).await;
    }
    assert!(
        world.held.bytes() <= CATALOG_BYTES,
        "{}",
        world.held.bytes()
    );
}

#[tokio::test]
async fn prf_3_7_a_catalog_larger_than_the_bound_is_used_and_not_kept() {
    let world = World::new(1_000);
    world.source.give("ana", 100, Some("team"));
    assert_eq!(world.items("ana").await, Some(100));
    assert_eq!(world.held.bytes(), 0);
}

#[tokio::test]
async fn prf_3_7_a_change_of_permissions_told_to_the_port_is_used_at_once() {
    let world = World::new(CATALOG_BYTES);
    world.source.give("ana", 3, None);
    world.source.give("eva", 3, None);
    assert_eq!(world.items("ana").await, Some(3));
    assert_eq!(world.items("eva").await, Some(3));
    let before = world.held.bytes();
    world.source.give("ana", 2, None);
    assert_eq!(world.items("ana").await, Some(3), "nobody said it yet");
    world.held.changed(&person("ana"));
    assert_eq!(world.items("ana").await, Some(2));
    assert_eq!(world.items("eva").await, Some(3));
    assert_eq!(world.source.count(), 3, "only hers is asked for again");
    assert!(world.held.bytes() < before, "the old one is not kept");
}

#[tokio::test]
async fn prf_3_7_pri_6_a_person_who_loses_the_catalog_has_none_and_a_failure_is_not_the_old_one() {
    let world = World::new(CATALOG_BYTES);
    world.source.give("ana", 3, None);
    world.items("ana").await;
    world.held.changed(&person("ana"));
    *world.source.fails.lock().unwrap() = true;
    let asked = person("ana");
    let answer = world.held.catalog(&asked, InterfaceLanguage::English).await;
    assert_eq!(answer.unwrap_err().code_text(), "CYX_INTERNAL");
    *world.source.fails.lock().unwrap() = false;
    world.source.people.lock().unwrap().clear();
    assert_eq!(world.items("ana").await, None);
    assert_eq!(world.held.bytes(), 0);
}

/// Asks for the catalog of `ana` twice at once, both waiting for the source.
async fn two_at_once(world: &World) -> [tokio::task::JoinHandle<Option<usize>>; 2] {
    let asked = [(); 2].map(|()| {
        let held = Arc::clone(&world.held);
        tokio::spawn(async move {
            let ana = person("ana");
            let catalog = held.catalog(&ana, InterfaceLanguage::English).await;
            catalog.unwrap().map(|catalog| catalog.items.len())
        })
    });
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
    asked
}

#[tokio::test]
async fn prf_3_7_con_35_2_two_openings_at_once_ask_once() {
    let world = World::new(CATALOG_BYTES);
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    *world.source.gate.lock().unwrap() = Some(gate.clone());
    world.source.give("ana", 3, None);
    let asked = two_at_once(&world).await;
    gate.add_permits(1);
    for asked in asked {
        assert_eq!(asked.await.unwrap(), Some(3));
    }
    assert_eq!(world.source.count(), 1);
}

#[tokio::test]
async fn prf_3_7_a_change_during_the_question_is_not_answered_with_the_old_catalog() {
    let world = World::new(CATALOG_BYTES);
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    *world.source.gate.lock().unwrap() = Some(gate.clone());
    world.source.give("ana", 3, None);
    let asked = two_at_once(&world).await;
    world.source.give("ana", 2, None);
    world.held.changed(&person("ana"));
    gate.add_permits(2);
    for asked in asked {
        assert_eq!(asked.await.unwrap(), Some(2));
    }
    assert_eq!(world.source.count(), 2);
}
