//! Favorites and pinned items the person can no longer see: kept, left out of what they
//! receive, and received again when access returns (CON-19.2, CON-19.4, CON-46.6 to CON-46.8;
//! test cases 4 and 30 to 33 of person).

use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    EntryStateContentName, EntryStateContract, EntryStateCreated, EntryStateDocument,
    EntryStateKind, EntryStatePerson, Instant,
};
use ceyx_http_server::Reply;
use ceyx_library::entry::{entry_body, entry_sequence};
use ceyx_library::folder::{grants_body, grants_sequence};
use ceyx_roles::{Grant, Level};
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{ContentName, NewStep, SequenceName, StepHolding, StepWriter};
use ceyx_storage::tree::{Folder, FolderKind, TreeChange, apply_all, read_tree, write_parts};

use super::person::change_body;
use super::{ISSUER, Opening, Server, record_reply, reply_of, request};

/// No content is condemned.
struct NoneCondemned;

impl CondemnedContent for NoneCondemned {
    fn is_condemned(&self, _: &ContentName) -> Result<bool, Failure> {
        Ok(false)
    }
}

/// The identifier `text`.
fn id(text: &str) -> Identifier {
    Identifier::parse(text).unwrap()
}

impl Server {
    /// The writer of plain steps.
    fn writer(&self) -> StepWriter<'_> {
        StepWriter {
            store: &self.store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: ceyx_contracts::generated::Uuid::parse("01938f2a-0000-7000-8000-0000000000aa")
                .unwrap(),
        }
    }

    /// Writes `holding` as the next step of `sequence` after `after`.
    async fn put(
        &self,
        sequence: &SequenceName,
        after: Option<&ceyx_storage::sequence::Step>,
        holding: StepHolding,
    ) {
        let step = NewStep {
            holding,
            record_id: None,
            claim: None,
        };
        self.writer().write(sequence, after, step).await.unwrap();
    }

    /// The shared folders `f_open`, which `everyone` may view, and `f_closed`, which nobody may,
    /// with the dashboards `d_seen` in the first and `d_hidden` in the second.
    async fn library(&self) {
        let on = read_tree(&self.store, &self.forms).await.unwrap();
        let shared = |folder: &str, name: &str| {
            TreeChange::Create(Folder {
                id: id(folder),
                name: name.to_owned(),
                parent: None,
                kind: FolderKind::Shared,
                trash: None,
            })
        };
        let changes = vec![shared("f_open", "Open"), shared("f_closed", "Closed")];
        let tree = apply_all(&on, changes, &self.forms, 8).unwrap();
        let content = write_parts(&self.store, &tree, &NoneCondemned)
            .await
            .unwrap();
        let folders = SequenceName::new("folders").unwrap();
        self.put(&folders, tree.after(), content.holding).await;
        self.set_view(true).await;
        for (entry, folder) in [("d_seen", "f_open"), ("d_hidden", "f_closed")] {
            let body = entry_body(&dashboard(entry, folder)).unwrap();
            self.put(
                &entry_sequence(&id(entry)).unwrap(),
                None,
                StepHolding::State(body),
            )
            .await;
        }
    }

    /// Gives `everyone` view on `f_open`, or takes it away.
    async fn set_view(&self, view: bool) {
        let grants: Vec<Grant> = if view {
            vec![Grant {
                group: "everyone".to_owned(),
                level: Level::View,
            }]
        } else {
            Vec::new()
        };
        let sequence = grants_sequence(&id("f_open")).unwrap();
        let last = ceyx_storage::sequence::end_of(&self.store, &sequence)
            .await
            .unwrap();
        self.put(
            &sequence,
            last.as_ref(),
            StepHolding::State(grants_body(&grants).unwrap()),
        )
        .await;
    }
}

/// The state of the dashboard `entry` in `folder`.
fn dashboard(entry: &str, folder: &str) -> EntryStateDocument {
    let at = Instant::parse("2026-12-14T09:00:00.000Z").unwrap();
    EntryStateDocument {
        changed: at.clone(),
        contract: EntryStateContract::CeyxEntryState,
        contract_version: "1.0.0".to_owned(),
        created: EntryStateCreated {
            at,
            by: EntryStatePerson {
                issuer: ISSUER.to_owned(),
                subject: "a1b2c3d4-person-0009".to_owned(),
            },
        },
        description: None,
        draft: None,
        endorsed: None,
        first_version: EntryStateContentName {
            generation: SafeInteger::new(0).unwrap(),
            sha256: "cd".repeat(32),
        },
        folder: id(folder),
        id: id(entry),
        kind: EntryStateKind::Dashboard,
        name: entry.to_owned(),
        published: None,
        search: None,
        tags: None,
        trash: None,
        uses: None,
    }
}

impl Server {
    /// The reply the person receives of the record stored now, with only `seen` as favorites
    /// and pinned items, and no `recent`.
    async fn received(&self, seen: &[&str]) -> Reply {
        let (stored, state) = self.stored().await;
        let mut record = stored.unwrap();
        let ids: Vec<Identifier> = seen.iter().map(|item| id(item)).collect();
        record.favorites = (!ids.is_empty()).then_some(ids);
        record.pinned = None;
        record.recent = None;
        record_reply(&record, state)
    }
}

/// The `id`s of `ids`.
fn texts(ids: Option<&Vec<Identifier>>) -> Vec<&str> {
    ids.into_iter().flatten().map(Identifier::as_str).collect()
}

/// The favorites as the JSON member of a change.
fn favorites(ids: &[&str]) -> String {
    let items: Vec<String> = ids.iter().map(|item| format!("\"{item}\"")).collect();
    format!(",\"favorites\":[{}]", items.join(","))
}

#[tokio::test]
async fn con_46_6_con_19_4_case_30_case_4_a_favorite_no_longer_seen_is_kept_and_shown_again() {
    let server = Server::new();
    server.library().await;
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let session = server.open(Opening::computer(0x41)).await;
    let first = change_body(0, "", &favorites(&["f_open", "d_seen"]));
    let patch = request("PATCH", "/api/v1/me", Some(&session.cookie), &first);
    let reply = reply_of(&routes, patch).await;
    assert_eq!(reply, server.received(&["f_open", "d_seen"]).await);
    server.set_view(false).await;
    let get = request("GET", "/api/v1/me", Some(&session.cookie), "");
    assert_eq!(reply_of(&routes, get).await, server.received(&[]).await);
    let second = change_body(1, "", &favorites(&["d_new"]));
    let patch = request("PATCH", "/api/v1/me", Some(&session.cookie), &second);
    let reply = reply_of(&routes, patch).await;
    assert_eq!(reply, server.received(&[]).await);
    let stored = server.stored().await.0.unwrap();
    assert_eq!(
        texts(stored.favorites.as_ref()),
        ["d_new", "f_open", "d_seen"]
    );
    server.set_view(true).await;
    let get = request("GET", "/api/v1/me", Some(&session.cookie), "");
    assert_eq!(
        reply_of(&routes, get).await,
        server.received(&["f_open", "d_seen"]).await
    );
}

#[tokio::test]
async fn con_46_7_case_32_a_favorite_naming_nothing_or_what_is_hidden_is_kept_alike() {
    let server = Server::new();
    server.library().await;
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let session = server.open(Opening::computer(0x42)).await;
    let body = change_body(
        0,
        "",
        &favorites(&["f_open", "d_seen", "d_nothing", "d_hidden"]),
    );
    let patch = request("PATCH", "/api/v1/me", Some(&session.cookie), &body);
    let reply = reply_of(&routes, patch).await;
    assert_eq!(reply, server.received(&["f_open", "d_seen"]).await);
    let stored = server.stored().await.0.unwrap();
    assert_eq!(
        texts(stored.favorites.as_ref()),
        ["f_open", "d_seen", "d_nothing", "d_hidden"]
    );
}

#[tokio::test]
async fn con_46_6_case_31_the_limit_counts_the_items_kept_unseen() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let session = server.open(Opening::computer(0x43)).await;
    let two = change_body(0, "", ",\"pinned\":[\"d_gone_1\",\"d_gone_2\"]");
    let patch = request("PATCH", "/api/v1/me", Some(&session.cookie), &two);
    assert_eq!(reply_of(&routes, patch).await, server.received(&[]).await);
    let pins: Vec<String> = (0..19).map(|index| format!("\"d_pin_{index}\"")).collect();
    let more = change_body(1, "", &format!(",\"pinned\":[{}]", pins.join(",")));
    let patch = request("PATCH", "/api/v1/me", Some(&session.cookie), &more);
    let reply = reply_of(&routes, patch).await;
    assert_eq!(
        reply,
        Reply::failure(Failure::new(
            ceyx_contracts::error::ErrorCode::PERSON_TOO_MANY
        ))
    );
    assert_eq!(server.stored().await.1, 1);
}

#[tokio::test]
async fn con_46_8_con_19_2_case_33_no_recent_is_answered_in_0_3_0() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let session = server.open(Opening::computer(0x44)).await;
    let recent = ",\"recent\":[{\"id\":\"d_sales\",\"current_visit\":{\"at\":\
                  \"2026-12-14T09:00:00Z\",\"publication\":\"sha256:\
                  3333333333333333333333333333333333333333333333333333333333333333\"}}]";
    let body = change_body(0, "", recent);
    let patch = request("PATCH", "/api/v1/me", Some(&session.cookie), &body);
    assert_eq!(reply_of(&routes, patch).await, server.received(&[]).await);
    let get = request("GET", "/api/v1/me", Some(&session.cookie), "");
    assert_eq!(reply_of(&routes, get).await, server.received(&[]).await);
}
