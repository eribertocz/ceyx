//! The events of the library (CON-14.13), carried between servers by the "done" of the act
//! (CON-14.4), and the streams of a session an administrator ends (CON-14.6).

use std::collections::BTreeMap;
use std::sync::Arc;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid;
use ceyx_index::follow::FeedSink;
use ceyx_roles::Role;
use ceyx_storage::feed::{FeedRecord, Notice, Outcome};
use ceyx_storage::sequence::{SequenceName, StepNumber, StepPlace};

use super::{Session, Setup, event_of, groups, next, settle, sink};
use crate::{ActFuture, EventStreams, HeldSession, LibraryAct, LibraryActs, LibraryViews};

/// The folder `text`.
pub(super) fn folder(text: &str) -> Identifier {
    Identifier::parse(text).unwrap()
}

/// Who may view what: the groups that view each folder, and the groups whose level changed.
#[derive(Clone, Default)]
pub(super) struct Views {
    /// The groups that may view each folder.
    pub(super) viewers: BTreeMap<String, Vec<&'static str>>,
    /// The groups that gained or lost a level.
    pub(super) changed: Vec<&'static str>,
}

impl LibraryViews for Views {
    fn may_view(&self, session: &HeldSession, folder: &Identifier) -> bool {
        self.viewers
            .get(folder.as_str())
            .is_some_and(|viewers| session.groups.iter().any(|group| viewers.contains(&group)))
    }

    fn level_changed(&self, session: &HeldSession) -> bool {
        session
            .groups
            .iter()
            .any(|group| self.changed.contains(&group))
    }
}

/// What [`LibraryActs::act_of`] gives.
type Found = Result<Option<(LibraryAct, Box<dyn LibraryViews>)>, Failure>;

/// The acts a feed carries: one act for every step.
pub(super) struct Acts(pub(super) LibraryAct, pub(super) Views);

impl LibraryActs for Acts {
    fn act_of<'a>(&'a self, _place: &'a StepPlace) -> ActFuture<'a> {
        let found: Found = Ok(Some((self.0.clone(), Box::new(self.1.clone()))));
        Box::pin(std::future::ready(found))
    }
}

/// A live session of `seed` with `role` and `in_groups`, and a stream of it on `streams`.
pub(super) async fn streaming(
    setup: &Setup,
    streams: &Arc<EventStreams>,
    seed: u8,
    role: Role,
    in_groups: &[&str],
) -> (Session, tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>) {
    let mut session = Session::new(seed);
    let mut record = session.record.clone();
    record.role = role;
    record.groups = groups(in_groups);
    session.write(setup, record).await;
    let (stream_sink, received) = sink();
    streams
        .open(&setup.steps(), session.sequence.clone(), None, stream_sink)
        .await
        .unwrap();
    (session, received)
}

/// The "done" of step 2 of `entries/d_a`, as the feed of another server carries it.
pub(super) fn done_record() -> (Uuid, StepPlace, FeedRecord) {
    let feed = Uuid::parse("0193b0a0-0000-7000-8000-00000000000b").unwrap();
    let place = StepPlace {
        sequence: SequenceName::new(&format!("feeds/{}", feed.as_str())).unwrap(),
        number: StepNumber::FIRST,
    };
    let record = FeedRecord::Done {
        sequence: SequenceName::new("entries/d_a").unwrap(),
        number: StepNumber::FIRST.next().unwrap(),
        outcome: Outcome::Done,
    };
    (feed, place, record)
}

/// The names and folders of the events received, until quiet.
pub(super) async fn received_events(
    received: &mut tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
) -> Vec<(String, Option<String>)> {
    let mut events = Vec::new();
    settle().await;
    while let Ok(message) = received.try_recv() {
        let (document, _, name) = event_of(&message);
        events.push((
            name,
            document.about.map(|about| about.folder.as_str().to_owned()),
        ));
        settle().await;
    }
    events
}

#[tokio::test]
async fn con_14_4_con_14_13_case_32_a_rename_on_server_1_reaches_a_reader_on_server_2() {
    let setup = Setup::new();
    let server_two = setup.streams();
    let (_reader, mut received) =
        streaming(&setup, &server_two, 31, Role::Reader, &["sales"]).await;
    let views = Views {
        viewers: BTreeMap::from([("f_a".to_owned(), vec!["sales"])]),
        changed: Vec::new(),
    };
    let (feed, place, record) = done_record();
    server_two.record(&feed, &place, &[record]);
    let act = LibraryAct {
        folders: vec![folder("f_a")],
        grants_changed: false,
        published: None,
    };
    server_two.read_noted_acts(&Acts(act, views)).await.unwrap();
    assert_eq!(
        received_events(&mut received).await,
        [("library_changed".to_owned(), Some("f_a".to_owned()))]
    );
}

#[tokio::test]
async fn con_14_13_case_33_set_grants_tells_the_group_that_gained_and_every_administrator() {
    let setup = Setup::new();
    let streams = setup.streams();
    let (_g, mut gained) = streaming(&setup, &streams, 32, Role::Reader, &["g"]).await;
    let (_o, mut other) = streaming(&setup, &streams, 33, Role::Reader, &["other"]).await;
    let (_a, mut admin) = streaming(&setup, &streams, 34, Role::Administrator, &["admins"]).await;
    let views = Views {
        viewers: BTreeMap::new(),
        changed: vec!["g"],
    };
    let act = LibraryAct {
        folders: Vec::new(),
        grants_changed: true,
        published: None,
    };
    streams.library_acted(&act, &views).unwrap();
    let capabilities = [("capabilities_changed".to_owned(), None)];
    assert_eq!(received_events(&mut gained).await, capabilities);
    assert_eq!(received_events(&mut admin).await, capabilities);
    assert!(received_events(&mut other).await.is_empty());
}

#[tokio::test]
async fn con_14_13_case_34_a_move_names_the_folder_left_and_the_folder_reached() {
    let setup = Setup::new();
    let streams = setup.streams();
    let (_a, mut reader_a) = streaming(&setup, &streams, 35, Role::Reader, &["of_a"]).await;
    let (_b, mut reader_b) = streaming(&setup, &streams, 36, Role::Reader, &["of_b"]).await;
    let views = Views {
        viewers: BTreeMap::from([
            ("f_a".to_owned(), vec!["of_a"]),
            ("f_b".to_owned(), vec!["of_b"]),
        ]),
        changed: Vec::new(),
    };
    let act = LibraryAct {
        folders: vec![folder("f_a"), folder("f_b")],
        grants_changed: false,
        published: None,
    };
    streams.library_acted(&act, &views).unwrap();
    let only = |name: &str| [("library_changed".to_owned(), Some(name.to_owned()))];
    assert_eq!(received_events(&mut reader_a).await, only("f_a"));
    assert_eq!(received_events(&mut reader_b).await, only("f_b"));
}

#[tokio::test]
async fn con_14_13_case_35_thirty_renames_within_a_second_are_one_event_per_folder() {
    let setup = Setup::new();
    let streams = setup.streams();
    let (_r, mut reader) = streaming(&setup, &streams, 37, Role::Reader, &["sales"]).await;
    let views = Views {
        viewers: BTreeMap::from([("f_a".to_owned(), vec!["sales"])]),
        changed: Vec::new(),
    };
    let act = LibraryAct {
        folders: vec![folder("f_a")],
        grants_changed: false,
        published: None,
    };
    for _ in 0..30 {
        streams.library_acted(&act, &views).unwrap();
    }
    assert_eq!(received_events(&mut reader).await.len(), 1);
    setup.clock.advance(std::time::Duration::from_secs(1));
    streams.library_acted(&act, &views).unwrap();
    assert_eq!(received_events(&mut reader).await.len(), 1);
}

#[tokio::test]
async fn con_14_13_case_36_an_import_into_a_personal_folder_goes_only_to_its_owner() {
    let setup = Setup::new();
    let streams = setup.streams();
    let (_owner, mut owner) = streaming(&setup, &streams, 38, Role::Author, &["owner"]).await;
    let (_other, mut other) = streaming(&setup, &streams, 39, Role::Author, &["other"]).await;
    let views = Views {
        viewers: BTreeMap::from([("f_personal".to_owned(), vec!["owner"])]),
        changed: Vec::new(),
    };
    let act = LibraryAct {
        folders: vec![folder("f_personal")],
        grants_changed: false,
        published: None,
    };
    streams.library_acted(&act, &views).unwrap();
    assert_eq!(received_events(&mut owner).await.len(), 1);
    assert!(received_events(&mut other).await.is_empty());
}

#[tokio::test]
async fn con_14_6_the_streams_of_a_session_an_administrator_ends_receive_session_ended() {
    let setup = Setup::new();
    let streams = setup.streams();
    let (mut ended, mut received) = streaming(&setup, &streams, 40, Role::Reader, &["sales"]).await;
    ended.end(&setup).await;
    let number = ended.last.as_ref().unwrap().number();
    let (feed, place, _) = done_record();
    let notice = FeedRecord::Notice(Notice::SessionStep {
        sequence: ended.sequence.clone(),
        number,
    });
    streams.record(&feed, &place, &[notice]);
    streams.read_noted(&setup.steps()).await.unwrap();
    let (_, _, name) = event_of(&next(&mut received).await.unwrap());
    assert_eq!(name, "session_ended");
    assert_eq!(next(&mut received).await, None);
    assert_eq!(streams.streams_of(&ended.sequence).unwrap(), 0);
}

/// Acts that the store fails to read.
struct Unreadable;

impl LibraryActs for Unreadable {
    fn act_of<'a>(&'a self, _place: &'a StepPlace) -> ActFuture<'a> {
        let found: Found = Err(Failure::internal());
        Box::pin(std::future::ready(found))
    }
}

#[tokio::test]
async fn con_14_4_an_act_the_store_fails_to_read_is_read_again_at_the_next_call() {
    let setup = Setup::new();
    let server_two = setup.streams();
    let (_reader, mut received) =
        streaming(&setup, &server_two, 37, Role::Reader, &["sales"]).await;
    let (feed, place, record) = done_record();
    server_two.record(&feed, &place, &[record]);
    assert!(server_two.read_noted_acts(&Unreadable).await.is_err());
    assert!(received_events(&mut received).await.is_empty());
    let views = Views {
        viewers: BTreeMap::from([("f_a".to_owned(), vec!["sales"])]),
        changed: Vec::new(),
    };
    let act = LibraryAct {
        folders: vec![folder("f_a")],
        grants_changed: false,
        published: None,
    };
    server_two.read_noted_acts(&Acts(act, views)).await.unwrap();
    assert_eq!(
        received_events(&mut received).await,
        [("library_changed".to_owned(), Some("f_a".to_owned()))]
    );
}
