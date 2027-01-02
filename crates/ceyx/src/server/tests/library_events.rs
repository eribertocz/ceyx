//! What an act of the library tells the event streams (CON-14.13): which folder, to whom, and
//! whether who may see or do what changed; each act once. One server makes the acts; the other
//! works them out from the state its index holds and the state of the store.

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::{
    DocumentLimits, Identifier, MaxDepth, MaxDocumentBytes, Node, canonical_bytes,
    read_open_json_object,
};
use ceyx_contracts::generated::{EntryStateDocument, StepBody, write_entry_state};
use ceyx_events::{HeldSession, LibraryAct, LibraryActs, LibraryViews, SessionTimes};
use ceyx_http_server::Handler;
use ceyx_index::session::SessionPerson;
use ceyx_library::entry::state_of_body;
use ceyx_library::folder::personal_folder_id_in;
use ceyx_roles::{Groups, Role};
use ceyx_storage::sequence::{
    NewStep, SequenceName, Step, StepHolding, StepNumber, StepPlace, WriteOutcome,
};
use ceyx_storage::tree::{FolderOwner, read_tree};

use super::door::json_body;
use super::folder;
use super::library::{Running, block_on, new_folder, post, server};
use crate::server::handlers::ServerPorts;
use crate::server::rounds::follow_feeds;

/// The tables of the servers: an administrator, and the readers and authors of two groups.
const TABLES: &str = "\n[roles]\nadministrators = [\"bi-authors\"]\n\
                      authors = [\"finance-team\", \"sales-team\"]\n\
                      shareable_groups = [{ group = \"sales-team\", name = \"Sales\" }]\n";

/// A published dashboard as its state holds it.
const ENTRY: &str =
    include_str!("../../../../../contracts/examples/ceyx.entry_state/published_dashboard.json");

/// The two servers and the cookie of the administrator of the first.
struct Two {
    /// The one that makes the acts.
    acting: Running,
    /// The one that hears of them.
    hearing: Running,
    /// The session cookie of the administrator.
    cookie: String,
}

/// What an act told: the act and who may view what.
type Told = (LibraryAct, Box<dyn LibraryViews>);

impl Two {
    /// Two servers of the store folder `name`, both loaded.
    async fn load(self) -> Self {
        tokio::spawn(follow_feeds(self.acting.shared, false));
        tokio::spawn(follow_feeds(self.hearing.shared, false));
        self.acting.round().await;
        self.hearing.round().await;
        self
    }

    /// The JSON answered to `POST target` with the request `request` and its fields `fields`.
    async fn act(&self, target: &str, request: &str, fields: &str) -> String {
        let body = format!(
            "{{\"contract\":\"ceyx.library_request\",\"contract_version\":\"1.0.0\",\
             \"request\":\"{request}\",{fields}}}"
        );
        let asked = post(target, &self.cookie, &body);
        let reply = format!("{:?}", self.acting.door.handle(asked).await);
        assert!(reply.contains("body: Json("), "{reply}");
        json_body(&reply)
    }

    /// Creates the folder `name` at the top: its `id` and `identity`.
    async fn folder(&self, name: &str) -> (Identifier, String) {
        let asked = new_folder(&self.cookie, name);
        let created = json_body(&format!("{:?}", self.acting.door.handle(asked).await));
        (id(&member(&created, "id")), member(&created, "identity"))
    }

    /// What the hearing server tells of the act of the sequence `sequence`.
    async fn told(&self, sequence: &str) -> Option<Told> {
        let place = StepPlace {
            sequence: SequenceName::new(sequence).unwrap(),
            number: StepNumber::FIRST,
        };
        ServerPorts(self.hearing.shared)
            .act_of(&place)
            .await
            .unwrap()
    }
}

/// Two servers of the store folder `name`, not loaded yet.
fn two(name: &str) -> Two {
    let folder = folder(name);
    let (acting, cookie) = server(&folder, TABLES, true);
    let (hearing, _) = server(&folder, TABLES, false);
    Two {
        acting,
        hearing,
        cookie,
    }
}

/// The value of the first member `name` of the JSON `text`, a string.
fn member(text: &str, name: &str) -> String {
    let start = text.find(&format!("\"{name}\":\"")).unwrap() + name.len() + 4;
    let end = start + text[start..].find('"').unwrap();
    text[start..end].to_owned()
}

/// The `id` written `text`.
fn id(text: &str) -> Identifier {
    Identifier::parse(text).unwrap()
}

/// The session of `subject` with the role `role` and the group `group`.
fn session(subject: &str, role: Role, group: &str) -> HeldSession {
    let now = WallTime::from_unix_nanoseconds(1_800_000_000_000_000_000);
    HeldSession {
        openings: Vec::new(),
        number: StepNumber::FIRST,
        person: SessionPerson::new("https://id.example.com".to_owned(), subject.to_owned()),
        role,
        groups: Groups::from_claim(Some(&Node::List(vec![Node::Text(group.to_owned())]))),
        times: SessionTimes {
            started: now,
            last_used: now,
        },
    }
}

/// Writes in `server` the state of the entry of [`ENTRY`] in the folder `folder`, after `last`.
async fn write_entry(server: &Running, folder: &Identifier, last: Option<&Step>) -> Step {
    let mut document = entry();
    document.folder = folder.clone();
    let tree = write_entry_state(&document);
    assert!(!canonical_bytes(&tree).is_empty());
    let step = NewStep {
        holding: StepHolding::State(body(tree)),
        record_id: None,
        claim: None,
    };
    let sequence = entry_sequence();
    let writer = &server.shared.library.writer;
    match writer.write(&sequence, last, step).await.unwrap() {
        WriteOutcome::Written(step) => step,
        WriteOutcome::Taken(_) => panic!("the step was taken"),
    }
}

/// The document of [`ENTRY`].
fn entry() -> EntryStateDocument {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(1_000_000).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    };
    let tree = read_open_json_object(ENTRY.as_bytes(), limits).unwrap();
    let id = id(&member_of_example());
    state_of_body(&body(tree), &id).unwrap()
}

/// The `id` of [`ENTRY`].
fn member_of_example() -> String {
    member(&ENTRY.replace("\": \"", "\":\""), "id")
}

/// The sequence of the entry of [`ENTRY`].
fn entry_sequence() -> SequenceName {
    SequenceName::new(&format!("entries/{}", member_of_example())).unwrap()
}

/// The body of a state holding `tree`.
fn body(tree: Node) -> StepBody {
    StepBody {
        contract: "ceyx.entry_state".to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: tree,
    }
}

#[test]
fn con_14_13_case_33_grants_tell_the_group_that_gains_and_no_other_group() {
    let two = two("events-grants");
    block_on(async {
        let two = two.load().await;
        let (sales, on) = two.folder("Sales").await;
        let (act, views) = two.told("folders").await.unwrap();
        assert_eq!(act.folders, std::slice::from_ref(&sales));
        assert!(!act.grants_changed, "a folder without grants gives nothing");
        let reader = session("reader", Role::Author, "sales-team");
        let other = session("other", Role::Author, "finance-team");
        assert!(!views.may_view(&reader, &sales));
        let target = format!("/api/v1/folders/{}/acts", sales.as_str());
        let fields =
            format!("\"on\":\"{on}\",\"grants\":[{{\"group\":\"sales-team\",\"level\":\"view\"}}]");
        two.act(&target, "set_grants", &fields).await;
        let grants = format!("grants/{}", sales.as_str());
        let (act, views) = two.told(&grants).await.unwrap();
        assert_eq!(act.folders, std::slice::from_ref(&sales));
        assert!(act.grants_changed);
        assert!(views.level_changed(&reader) && views.may_view(&reader, &sales));
        assert!(!views.level_changed(&other) && !views.may_view(&other, &sales));
        assert!(two.told(&grants).await.is_none(), "an act is told once");
        two.act(
            &target,
            "delete_folder",
            &format!(
                "\"on\":\"{}\"",
                member(&read(&two, &sales).await, "identity")
            ),
        )
        .await;
        let (act, views) = two.told("folders").await.unwrap();
        assert_eq!(act.folders, std::slice::from_ref(&sales));
        assert!(act.grants_changed, "the group loses its level");
        assert!(views.level_changed(&reader) && views.may_view(&reader, &sales));
    });
}

/// The folder `id` as the administrator reads it.
async fn read(two: &Two, id: &Identifier) -> String {
    let headers = [("Cookie", two.cookie.as_str()), ("Ceyx-Request", "auto")];
    let target = format!("/api/v1/folders/{}", id.as_str());
    let reply = two.acting.door.handle(super::door::get(&target, &headers));
    json_body(&format!("{:?}", reply.await))
}

#[test]
fn con_14_13_case_34_an_entry_moved_names_the_folder_left_and_the_folder_reached() {
    let two = two("events-move");
    block_on(async {
        let two = two.load().await;
        let (sales, _) = two.folder("Sales").await;
        let (finance, _) = two.folder("Finance").await;
        let _ = two.told("folders").await;
        let sequence = entry_sequence();
        let first = write_entry(&two.acting, &sales, None).await;
        let (act, _) = two.told(sequence.as_str()).await.unwrap();
        assert_eq!(act.folders, std::slice::from_ref(&sales));
        let second = write_entry(&two.acting, &finance, Some(&first)).await;
        let (act, _) = two.told(sequence.as_str()).await.unwrap();
        assert_eq!(act.folders, [sales, finance.clone()]);
        assert!(!act.grants_changed);
        write_entry(&two.acting, &finance, Some(&second)).await;
        let (act, _) = two.told(sequence.as_str()).await.unwrap();
        assert_eq!(act.folders, [finance]);
        assert!(two.told(sequence.as_str()).await.is_none());
    });
}

#[test]
fn con_14_13_case_36_a_personal_folder_is_told_only_to_its_owner() {
    let two = two("events-personal");
    block_on(async {
        let two = two.load().await;
        let personal = personal_folder(&two).await;
        let (act, views) = two.told("folders").await.unwrap();
        assert_eq!(act.folders, std::slice::from_ref(&personal));
        let owner = session("person-0001", Role::Author, "finance-team");
        let administrator = session("another", Role::Administrator, "bi-authors");
        assert!(views.may_view(&owner, &personal));
        assert!(!views.may_view(&administrator, &personal));
    });
}

/// Creates a folder in the personal folder of the administrator, which stores the personal
/// folder (ROL-10.1): the `id` of the personal folder.
async fn personal_folder(two: &Two) -> Identifier {
    let owner = FolderOwner {
        issuer: "https://id.example.com".to_owned(),
        subject: "person-0001".to_owned(),
    };
    let shared = two.acting.shared;
    let tree = read_tree(shared.store, &shared.library.forms)
        .await
        .unwrap();
    let id = personal_folder_id_in(&tree, &owner).unwrap();
    let fields = format!("\"parent\":\"{}\",\"name\":\"Drafts\"", id.as_str());
    two.act("/api/v1/folders", "create_folder", &fields).await;
    id
}
