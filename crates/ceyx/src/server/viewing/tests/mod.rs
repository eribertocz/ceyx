//! Viewing in the server: over a store folder, with the session of a person who signed in, a manual
//! clock, and the test implementation of Accipiter (PRF-2.12) where a dashboard is opened.

mod dashboards;
mod ends;
mod laboratory;
mod records;
mod served;
mod sessions;
mod visits;
mod works;

use std::path::Path;
use std::sync::Arc;

use ceyx_accipiter_client::Accipiter;
use ceyx_contracts::document::{
    DocumentLimits, Identifier, MaxDepth, MaxDocumentBytes, canonical_bytes, read_open_json_object,
};
use ceyx_contracts::generated::{Identity, StepBody, Uuid};
use ceyx_library::entry::entry_sequence;
use ceyx_roles::{Groups, Person, Role};
use ceyx_sign_in::accipiter_token::TokenAcceptance;
use ceyx_sign_in::attempt::SecretText;
use ceyx_storage::removal::{read_sequence, save_content};
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding, WriteOutcome};
use ceyx_text::collation::InterfaceLanguage;
use ceyx_viewing::Reader;

use crate::server::handlers::ServerPorts;
use crate::server::shared::Shared;
use crate::server::tests::accipiter::silent;
use crate::server::tests::door::json_body;
use crate::server::tests::folder;
use crate::server::tests::library::{ADMINISTRATORS, Running, new_folder, post, server_with};
use crate::server::watched_store::hexadecimal;

/// The dashboard of the tests: its `id` as an entry.
pub(super) const SALES: &str = "d_sales_overview";

/// The state of a published dashboard.
const ENTRY: &str =
    include_str!("../../../../../../contracts/examples/ceyx.entry_state/published_dashboard.json");

/// The digits the example writes for the content of its published version.
const PUBLISHED: &str = "1111111111111111111111111111111111111111111111111111111111111111";

/// A dashboard named `name` with the cards `p_kpi_01` and `p_kpi_02` of the model of the laboratory, as
/// its Dashboard A has them.
pub(super) fn dashboard(name: &str) -> String {
    let card = |number: u32| {
        format!(
            r#"{{"contract":"ceyx.panel","contract_version":"1.0.0","data":{{"comparisons":[{{"id":"c_year_before","kind":"same_period_last_year"}}],"date_range":{{"field":{{"reference":"sales.order_date"}},"from":"2026-01-01","to":"2026-06-30"}},"places":{{"trend_by":[{{"date_level":"month","field":{{"reference":"sales.order_date"}}}}],"value":[{{"metric":{{"reference":"amount_0{number}"}}}}]}}}},"id":"p_kpi_0{number}","title":"Panel","type":"kpi"}}"#
        )
    };
    let (first, second) = (card(1), card(2));
    format!(
        r#"{{"contract":"ceyx.dashboard","contract_version":"1.0.0","design_defaults":1,"id":"{SALES}","language":"en","name":"{name}","panels":[{first},{second}],"structure":[{{"tab":"t_sales"}}],"tabs":[{{"id":"t_sales","name":"Sales","placements":[{{"column":1,"columns":6,"panel":"p_kpi_01","row":1,"rows":4}},{{"column":7,"columns":6,"panel":"p_kpi_02","row":1,"rows":4}}]}}]}}"#
    )
}

/// A server whose administrator signed in, and a folder at the top of its library.
pub(super) struct Site {
    /// The server.
    pub(super) server: Running,
    /// The cookie of the session.
    pub(super) cookie: String,
    /// The folder.
    folder: String,
}

/// The current and whole index of `shared`, as a complete round leaves it.
pub(super) fn is_current(shared: &Shared) {
    shared.library.start.loaded().unwrap();
    shared
        .library
        .following
        .completed_at(shared.clock.monotonic());
}

impl Site {
    /// The site of the store folder `name`, with no answer of Accipiter.
    pub(super) async fn new(name: &str) -> Self {
        Self::with(&folder(name), silent()).await
    }

    /// The site of the store in `folder`, whose Accipiter is `accipiter`.
    pub(super) async fn with(folder: &Path, accipiter: Arc<dyn Accipiter>) -> Self {
        let folder = folder.to_owned();
        // The sign-in runs on a runtime of its own.
        let started = std::thread::spawn(move || {
            server_with(
                &folder,
                ADMINISTRATORS,
                true,
                (accipiter, |opened, _: &_| opened),
            )
        });
        let (server, cookie) = started.join().unwrap();
        Self::of(server, cookie).with_folder().await
    }

    /// The site with a folder at the top of its library.
    pub(super) async fn with_folder(self) -> Self {
        let mut site = self;
        let made = new_folder(&site.cookie, "Sales");
        let created = site.server.json(made).await;
        let (_, rest) = created.split_once("\"id\":\"").unwrap();
        rest.split('"').next().unwrap().clone_into(&mut site.folder);
        site
    }

    /// Another server of the store in `folder`, where nobody signs in.
    pub(super) fn beside(folder: &Path) -> Self {
        let (server, cookie) = server_with(
            folder,
            ADMINISTRATORS,
            false,
            (silent(), |opened, _: &_| opened),
        );
        Self::of(server, cookie)
    }

    /// The site of `server`, whose administrator has `cookie`, without a folder.
    pub(super) fn of(server: Running, cookie: String) -> Self {
        is_current(server.shared);
        Self {
            server,
            cookie,
            folder: String::new(),
        }
    }

    /// The ports of the server.
    pub(super) fn ports(&self) -> ServerPorts {
        ServerPorts(self.server.shared)
    }

    /// Writes the act that publishes `definition` as the dashboard, which the index then holds, and
    /// gives the version.
    pub(super) async fn publish(&self, definition: &str) -> Identity {
        let ports = self.ports();
        let shared = self.server.shared;
        let bytes = definition.as_bytes().to_vec();
        let content = save_content(shared.store, bytes, &ports).await.unwrap();
        let digits = hexadecimal(&content.digest());
        let state = ENTRY
            .replace(PUBLISHED, &digits)
            .replace("\"f_sales\"", &format!("\"{}\"", self.folder));
        self.write_state(&state).await;
        Identity::parse(&format!("sha256:{digits}")).unwrap()
    }

    /// Writes `state` as the next state of the dashboard, which the index then holds.
    pub(super) async fn write_state(&self, state: &str) {
        let shared = self.server.shared;
        let limits = DocumentLimits {
            bytes: MaxDocumentBytes::new(1 << 20).unwrap(),
            depth: MaxDepth::new(32).unwrap(),
        };
        let tree = read_open_json_object(state.as_bytes(), limits).unwrap();
        assert!(!canonical_bytes(&tree).is_empty());
        let step = NewStep {
            holding: StepHolding::State(StepBody {
                contract: "ceyx.entry_state".to_owned(),
                contract_version: "1.0.0".to_owned(),
                as_read: tree,
            }),
            record_id: None,
            claim: None,
        };
        let sequence = entry_sequence(&sales()).unwrap();
        let before = read_sequence(shared.store, &sequence).await.unwrap();
        let last = match before {
            ceyx_storage::removal::SequenceState::Open { last, .. } => last,
            ceyx_storage::removal::SequenceState::Gone { .. } => panic!("it is gone"),
        };
        let library = &shared.library;
        let written = library.writer.write(&sequence, last.as_ref(), step).await;
        assert!(matches!(written.unwrap(), WriteOutcome::Written(_)));
        let read = read_sequence(shared.store, &sequence).await.unwrap();
        let taken = library.index.take(shared.store, &library.forms, read);
        taken.await.unwrap();
    }

    /// The session of the person who signed in.
    pub(super) fn session(&self) -> SequenceName {
        let index = &self.server.shared.index;
        index.of_sid("provider-session-1").unwrap().remove(0)
    }

    /// Gives the session the access token of the generation it has, of the subject `ana` of the
    /// laboratory, with the acceptance `acceptance`, which never expires.
    pub(super) async fn token(&self, acceptance: TokenAcceptance) {
        let token = SecretText::new("any.eyJzdWIiOiJhbmEifQ.1".to_owned());
        self.ports()
            .change(&self.session(), &move |record| {
                record.tokens.access_token = token.clone();
                record.tokens.access_expires = None;
                record.tokens.acceptance = acceptance;
                true
            })
            .await
            .unwrap();
    }

    /// The person who signed in, as a reader of Viewing.
    pub(super) fn reader(&self) -> Reader {
        Reader {
            person: Person {
                issuer: "https://id.example.com".to_owned(),
                subject: "person-0001".to_owned(),
            },
            role: Role::Administrator,
            groups: Groups::default(),
            is_screen: false,
            language: InterfaceLanguage::English,
            session: self.session(),
            request_id: Uuid::parse("0190a000-0000-7000-8000-000000000001").unwrap(),
        }
    }

    /// The body of the answer to `POST target` with `body`.
    pub(super) async fn post(&self, target: &str, body: &str) -> String {
        let asked = post(target, &self.cookie, body);
        let reply = ceyx_http_server::Handler::handle(&self.server.door, asked).await;
        let reply = format!("{reply:?}");
        if reply.contains("body: Json(") {
            json_body(&reply)
        } else {
            reply
        }
    }
}

/// The dashboard of the tests.
pub(super) fn sales() -> Identifier {
    Identifier::parse(SALES).unwrap()
}
