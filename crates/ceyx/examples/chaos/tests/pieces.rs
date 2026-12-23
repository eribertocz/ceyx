//! The pieces of the chaos, each alone: the choices, the order, the ledger, the documents and the
//! settings.

use std::time::Duration;

use crate::breakage::{Breaks, Kind, Order, Reach, SERVERS};
use crate::dice::Dice;
use crate::documents::{asked, item_of};
use crate::installation::json::{list, read, text};
use crate::ledger::{Item, ItemKind, Ledger, Shape};
use crate::settings::{Plan, Settings, USAGE};
use crate::world::{Act, Change};

/// An entry named `name` in the folder `f_home`.
pub(super) fn entry(id: &str, identity: &str, name: &str) -> Item {
    Item {
        id: id.to_owned(),
        identity: identity.to_owned(),
        shape: Shape {
            kind: ItemKind::Entry,
            name: name.to_owned(),
            place: Some("f_home".to_owned()),
            tags: Vec::new(),
            in_trash: false,
        },
    }
}

#[test]
fn prf_9_4_the_smallest_order_of_the_acts_given_up_is_a_slow_store_alone() {
    let mut kinds = Order::new(1, Breaks::OnlySlow)
        .take(50)
        .flatten()
        .map(|breakage| breakage.kind);
    assert!(kinds.all(|kind| matches!(kind, Kind::Slow(..))));
}

/// The first `count` breakages of `seed`, as the night prints them.
fn printed(seed: u64, count: usize) -> Vec<String> {
    Order::new(seed, Breaks::Everything)
        .take(count)
        .flatten()
        .map(|breakage| breakage.to_string())
        .collect()
}

#[test]
fn prf_9_2_the_same_seed_gives_the_same_order_of_breakages() {
    assert_eq!(printed(7, 200), printed(7, 200));
    assert_ne!(printed(7, 200), printed(8, 200));
}

#[test]
fn prf_9_1_a_night_holds_every_breakage_and_no_clock_past_10_seconds() {
    let kinds: Vec<Kind> = Order::new(1, Breaks::Everything)
        .take(200)
        .flatten()
        .map(|breakage| breakage.kind)
        .collect();
    for server in 0..SERVERS {
        assert!(kinds.contains(&Kind::Kill(server)));
    }
    let holds = |wanted: fn(&Kind) -> bool| kinds.iter().any(wanted);
    assert!(holds(|kind| matches!(kind, Kind::Cut(Reach::All))));
    assert!(holds(|kind| matches!(kind, Kind::Cut(Reach::One(_)))));
    assert!(holds(|kind| matches!(kind, Kind::Slow(..))));
    assert!(holds(|kind| matches!(kind, Kind::Errors(..))));
    assert!(holds(|kind| matches!(kind, Kind::LostAnswers(..))));
    assert!(holds(
        |kind| matches!(kind, Kind::Clock(_, ahead) if *ahead < 0)
    ));
    for kind in kinds {
        if let Kind::Clock(_, ahead) = kind {
            assert!((1..=10_000).contains(&ahead.abs()), "{ahead}");
        }
    }
}

#[test]
fn prf_9_2_what_one_part_draws_changes_nothing_of_another() {
    let (one, again, other) = (Dice::new(5, 0), Dice::new(5, 0), Dice::new(5, 1));
    for _ in 0..10 {
        other.below(100);
    }
    let drawn = |dice: &Dice| (0..20).map(|_| dice.below(1_000)).collect::<Vec<_>>();
    assert_eq!(drawn(&one), drawn(&again));
    assert_eq!(one.below(0), 0);
    assert_eq!(one.one::<u8>(&[]), None);
    let time = one.time(5, 9);
    assert!((Duration::from_millis(5)..=Duration::from_millis(9)).contains(&time));
}

#[test]
fn prf_9_3_an_item_answered_done_that_is_not_listed_is_lost() {
    let mut ledger = Ledger::default();
    ledger.done(entry("e_1", "a", "Sales"));
    assert_eq!(ledger.len(), 1);
    assert!(ledger.compare(&[entry("e_1", "a", "Sales")]).is_empty());
    let found = ledger.compare(&[]);
    assert!(found[0].starts_with("e_1 is lost"), "{found:?}");
    let old = ledger.compare(&[entry("e_1", "a", "Before")]);
    assert!(old[0].contains("the acts answered left"), "{old:?}");
}

#[test]
fn prf_9_3_an_act_without_an_answer_leaves_the_item_as_it_was_or_as_it_asked() {
    let mut ledger = Ledger::default();
    let before = entry("e_1", "a", "Sales");
    let after = entry("e_1", "b", "Sales of 2026");
    ledger.done(before.clone());
    ledger.unanswered("e_1", after.shape.clone());
    assert_eq!(ledger.settled().count(), 0, "no act is made on a doubt");
    assert!(ledger.compare(std::slice::from_ref(&before)).is_empty());
    assert!(ledger.compare(std::slice::from_ref(&after)).is_empty());
    assert!(!ledger.compare(&[entry("e_1", "c", "Sales of")]).is_empty());
    // Not seen yet, it may still be done late.
    ledger.settle(std::slice::from_ref(&before));
    assert_eq!(ledger.settled().count(), 1);
    assert!(ledger.has_unanswered("e_1"));
    assert!(ledger.compare(std::slice::from_ref(&after)).is_empty());
    // Seen, it is a fact: the item never goes back.
    ledger.settle(std::slice::from_ref(&after));
    assert!(!ledger.has_unanswered("e_1"));
    assert!(!ledger.compare(&[before]).is_empty());
}

#[test]
fn prf_9_3_a_creation_without_an_answer_is_found_once_or_never() {
    let mut ledger = Ledger::default();
    let made = entry("e_1", "a", "Sales");
    ledger.unanswered_creation(made.shape.clone());
    assert!(ledger.compare(&[]).is_empty());
    assert!(ledger.compare(std::slice::from_ref(&made)).is_empty());
    let twice = [made.clone(), entry("e_2", "a", "Sales")];
    let found = ledger.compare(&twice);
    assert!(
        found
            .iter()
            .any(|line| line.contains("nobody asked for it"))
    );
    assert!(
        found
            .iter()
            .any(|line| line.contains("two items have the name"))
    );
    ledger.settle(std::slice::from_ref(&made));
    assert!(!ledger.compare(&[]).is_empty(), "seen once, it stays");
    let listed_twice = ledger.compare(&[made.clone(), made]);
    assert!(
        listed_twice
            .iter()
            .any(|line| line.contains("listed twice"))
    );
}

/// The request of `act`, which must be of the acts of `item`.
fn request_of(item: &Item, act: &Act) -> Option<String> {
    let asked = asked(act)?;
    let route = match item.shape.kind {
        ItemKind::Folder => "folders",
        ItemKind::Entry => "entries",
    };
    assert_eq!(asked.path, format!("/{route}/{}/acts", item.id));
    assert_eq!(asked.method, ceyx_http_client::Method::Post);
    let body = read(&asked.body).unwrap();
    assert_eq!(text(&body, "on"), Some(item.identity.as_str()));
    text(&body, "request").map(str::to_owned)
}

#[test]
fn prf_9_1_each_act_is_asked_of_its_route() {
    let entry = entry("e_1", "sha256:2", "Margin");
    let mut folder = Item {
        id: "f_1".to_owned(),
        ..entry.clone()
    };
    folder.shape.kind = ItemKind::Folder;
    let cases = [
        (
            Change::Rename("New".to_owned()),
            "rename",
            Some("rename_folder"),
        ),
        (Change::SetTags(vec!["a".to_owned()]), "set_tags", None),
        (Change::Move("f_2".to_owned()), "move", Some("move_folder")),
        (Change::Delete, "delete", Some("delete_folder")),
        (Change::Recover, "recover", Some("recover_folder")),
    ];
    for (change, of_entry, of_folder) in cases {
        let on = |item: &Item| Act::Change {
            item: item.clone(),
            change: change.clone(),
        };
        assert_eq!(request_of(&entry, &on(&entry)).as_deref(), Some(of_entry));
        assert_eq!(request_of(&folder, &on(&folder)).as_deref(), of_folder);
    }
}

#[test]
fn prf_9_1_a_folder_is_shared_with_every_team_at_once() {
    let mut folder = entry("f_1", "sha256:1", "Sales");
    folder.shape.kind = ItemKind::Folder;
    let act = Act::Share {
        folder: folder.clone(),
        teams: vec!["team-0".to_owned(), "team-1".to_owned()],
    };
    assert_eq!(request_of(&folder, &act).as_deref(), Some("set_grants"));
    let body = read(&asked(&act).unwrap().body).unwrap();
    let grants = list(&body, "grants");
    assert_eq!(grants.len(), 2);
    assert_eq!(text(&grants[1], "group"), Some("team-1"));
    assert_eq!(text(&grants[1], "level"), Some("manage"));
}

#[test]
fn prf_9_1_a_creation_is_a_folder_or_an_import_with_its_name() {
    let create = |kind, place: Option<&str>| Act::Create {
        kind,
        name: "Made by the chaos".to_owned(),
        place: place.map(str::to_owned),
    };
    let folder = asked(&create(ItemKind::Folder, Some("f_1"))).unwrap();
    let body = read(&folder.body).unwrap();
    assert_eq!(
        (folder.path.as_str(), text(&body, "parent")),
        ("/folders", Some("f_1"))
    );
    let top = asked(&create(ItemKind::Folder, None)).unwrap();
    assert_eq!(text(&read(&top.body).unwrap(), "parent"), None);
    let import = asked(&create(ItemKind::Entry, Some("f_1"))).unwrap();
    assert_eq!(import.path, "/entries?way=import&folder=f_1");
    assert_eq!(import.media_type, "application/zip");
    assert!(import.body.starts_with(b"PK"));
    assert!(
        asked(&create(ItemKind::Entry, None)).is_none(),
        "an import has a folder"
    );
}

#[test]
fn prf_9_3_an_item_is_read_from_the_document_of_its_contract() {
    let item = |json: &str| item_of(&read(json.as_bytes()).unwrap());
    let trashed = item(
        "{\"contract\":\"ceyx.entry\",\"id\":\"e_1\",\"identity\":\"sha256:1\",\"kind\":\
         \"dashboard\",\"name\":\"Margin\",\"folder\":\"f_1\",\"tags\":[\"a\"],\
         \"trash\":{\"from\":\"f_2\"}}",
    )
    .unwrap();
    assert_eq!(trashed.shape.place.as_deref(), Some("f_2"));
    assert!(trashed.shape.in_trash);
    assert_eq!(trashed.shape.tags, ["a"]);
    let personal = "{\"contract\":\"ceyx.folder\",\"id\":\"p_1\",\"identity\":\"sha256:1\",\
                    \"kind\":\"personal\",\"name\":\"Ada\"}";
    assert_eq!(item(personal), None);
    assert_eq!(item("{\"contract\":\"ceyx.error\"}"), None);
}

#[test]
fn prf_9_2_a_night_is_repeated_with_its_seed_and_its_minutes() {
    let variable = |name: &str| match name {
        "CEYX_LOAD_ENDPOINT" => Some("http://127.0.0.1:8333".to_owned()),
        _ => Some("invented".to_owned()),
    };
    let read = |arguments: &[&str]| {
        let arguments: Vec<String> = arguments.iter().map(|&part| part.to_owned()).collect();
        Settings::read(&arguments, &variable)
    };
    let night = read(&[]).unwrap();
    let night_of_an_hour = Plan {
        seed: 9,
        lasts: Duration::from_hours(1),
        breaks: Breaks::Everything,
    };
    assert_eq!(night.plan(9), night_of_an_hour);
    let again = read(&["--seed", "7", "--minutes", "2"]).unwrap();
    assert_eq!(again.plan(9).to_string(), "--seed 7 --minutes 2");
    let slow = read(&["--only", "slow", "--seed", "3"]).unwrap().plan(9);
    assert_eq!(slow.to_string(), "--seed 3 --minutes 60 --only slow");
    for wrong in [
        &["--seed"][..],
        &["--seed", "x"],
        &["--hours", "2"],
        &["--only", "x"],
    ] {
        assert_eq!(read(wrong), Err(USAGE.to_owned()));
    }
    assert_eq!(night.address(), "127.0.0.1:8333".parse().ok());
    let storage = night.storage("http://127.0.0.1:1", "chaos-1");
    assert!(storage.contains("endpoint = 'http://127.0.0.1:1'\nbucket = 'invented'"));
    let missing = Settings::read(&[], &|_| None);
    assert_eq!(missing, Err("CEYX_LOAD_ENDPOINT is not set".to_owned()));
}
