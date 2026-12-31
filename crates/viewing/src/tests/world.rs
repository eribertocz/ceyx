//! A server that views: Viewing over the laboratory, on a clock that moves only when a test says it,
//! with its sessions, its records and its visits in the hands of the test.

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_accipiter_client::{
    AccessToken, Accipiter, AccipiterClient, BrakeShare, CallReport, Caller, Catalog,
    RequestIdentifier, TokenStanding,
};
use ceyx_clock_and_randomness::{Clock, ManualClock, SystemClock, WallTime};
use ceyx_context_calculations::ExactCalculations;
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, Identifier, MaxDepth, MaxDocumentBytes,
    read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    DashboardDocument, Identity, Instant, OpeningDocument, PanelRequestDocument,
    PanelRequestScreen, Uuid, read_dashboard, read_panel_request,
};
use ceyx_crypto::SystemRandomness;
use ceyx_delivery::{CatalogFuture, CatalogOfPerson, Delivery};
use ceyx_http_client::HttpClient;
use ceyx_limits::{Maximums, PersonQueues, ServerLoad};
use ceyx_receipt_check::{
    FingerprintWorkers, KeysFuture, KeysUnavailable, ReceiptChecker, ReceiptKeyring, ReceiptKeys,
};
use ceyx_roles::{Groups, Person, Role};
use ceyx_sign_in::session::{OpeningChange, StoredOpening, change_opening, keep_opening};
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::session::TokenGeneration;
use ceyx_text::collation::InterfaceLanguage;

use tokio::sync::OnceCell;

use super::laboratory::Laboratory;
use super::planner::ToldPlanner;
use super::refusing::RefusingStreams;
use crate::{
    AcceptedCall, AccipiterPass, CallName, Dashboards, HeldCapabilities, OpenRequest, QueryOutcome,
    Reader, RecordFuture, ServedViewing, ServerFuture, SessionsOfReaders, StoredDashboard, Viewing,
    ViewingFailure, ViewingPorts, ViewingRecords, Visits,
};

/// The version every dashboard has.
pub(super) const VERSION: &str =
    "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// The dashboard: 60 cards `p_1`… and 8 lines `l_1`…, a card hidden on a phone, a filter.
fn definition() -> DashboardDocument {
    let panel = |id: &str, r#type: &str| {
        format!(
            r#"{{"contract":"ceyx.panel","contract_version":"1.0.0","data":{{"places":{{"value":[{{"metric":{{"reference":"amount_01"}}}}]}}}},"id":"{id}","title":"Panel","type":"{type}"}}"#
        )
    };
    let mut panels: Vec<String> = (1..=60)
        .map(|it| panel(&format!("p_{it}"), "kpi"))
        .collect();
    panels.extend((1..=8).map(|it| panel(&format!("l_{it}"), "line")));
    panels.push(panel("p_hidden", "kpi"));
    let text = format!(
        r#"{{"contract":"ceyx.dashboard","contract_version":"1.0.0","design_defaults":1,"id":"d_sales","language":"en","name":"Sales","structure":[{{"tab":"t_sales"}}],"tabs":[{{"id":"t_sales","name":"Sales","placements":[{{"column":1,"columns":6,"panel":"p_hidden","row":1,"rows":4,"visible_when":[{{"screen_is":"computer"}}]}}]}}],"filters":[{{"control":"list","fields":[{{"reference":"stores.region"}}],"id":"f_region","scope":{{"level":"dashboard"}}}}],"panels":[{}]}}"#,
        panels.join(",")
    );
    let read = read_document(
        text.as_bytes(),
        ContractName::Dashboard,
        &[ContractVersion::parse("1.0.0").unwrap()],
        limits(),
        &|_| true,
    );
    read_dashboard(&read.unwrap()).unwrap()
}

/// Limits no document of the tests reaches.
fn limits() -> DocumentLimits {
    DocumentLimits {
        bytes: MaxDocumentBytes::new(4 << 20).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    }
}

/// The request of a call of `screen` on `open`, whose asks are the JSON `asks`, with the members
/// `more`.
pub(super) fn request(open: &str, screen: &str, asks: &str, more: &str) -> PanelRequestDocument {
    let text = format!(
        r#"{{"contract":"ceyx.panel_request","contract_version":"1.0.0","open":"{open}","dashboard":"d_sales","version":"{VERSION}","view":{{"state":{{"contract":"ceyx.view_state","contract_version":"1.0.0","dashboard":"d_sales","form":"differences"}}}},"screen":"{screen}","asks":[{asks}]{more}}}"#
    );
    let read = read_document(
        text.as_bytes(),
        ContractName::PanelRequest,
        &[ContractVersion::parse("1.0.0").unwrap()],
        limits(),
        &|_| true,
    );
    read_panel_request(&read.unwrap()).unwrap()
}

/// The ask `name` of the values of `panel`.
pub(super) fn ask(name: &str, panel: &str) -> String {
    format!(r#"{{"ask":"{name}","part":"values","panel":"{panel}","sequence":1}}"#)
}

/// The asks of the values of each of `panels`, each named as its panel.
pub(super) fn asks(panels: &[&str]) -> String {
    let asks: Vec<String> = panels.iter().map(|panel| ask(panel, panel)).collect();
    asks.join(",")
}

/// Gives the dashboard `d_sales` to who may view it.
struct Published {
    /// Its definition.
    definition: Arc<DashboardDocument>,
    /// Whether nobody may view it any more.
    is_withdrawn: Arc<Mutex<bool>>,
}

impl Dashboards for Published {
    fn published<'a>(
        &'a self,
        _: &'a Reader,
        dashboard: &'a Identifier,
        _: Option<&'a Identity>,
    ) -> ServerFuture<'a, StoredDashboard> {
        let is_there = dashboard.as_str() == "d_sales" && !*self.is_withdrawn.lock().unwrap();
        let found = is_there.then(|| StoredDashboard {
            version: Identity::parse(VERSION).unwrap(),
            definition: Arc::clone(&self.definition),
        });
        let found = found.ok_or(Failure::new(ErrorCode::LIB_NOT_FOUND));
        Box::pin(std::future::ready(found))
    }
}

/// The sessions, as every server of the test sees them in storage.
#[derive(Default)]
pub(super) struct Sessions {
    /// The openings of each.
    openings: Mutex<BTreeMap<SequenceName, Vec<StoredOpening>>>,
    /// How many times a token was renewed.
    pub(super) renewed: AtomicU32,
    /// How many times something was written.
    pub(super) kept: AtomicU32,
    /// How many queries must have ended before a session opened again is kept.
    pub(super) ends_awaited: AtomicUsize,
    /// What says how many did.
    records: Arc<Records>,
}

impl Sessions {
    /// The opening `open` of `session`.
    pub(super) fn opening_now(&self, session: &SequenceName, open: &str) -> Option<StoredOpening> {
        let openings = self.openings.lock().unwrap();
        let mut found = openings.get(session)?.iter();
        found.find(|opening| opening.open == open).cloned()
    }
}

impl SessionsOfReaders for Sessions {
    fn pass<'a>(&'a self, _: &'a SequenceName) -> ServerFuture<'a, AccipiterPass> {
        let generation = u64::from(self.renewed.load(Ordering::SeqCst)) + 1;
        Box::pin(std::future::ready(Ok(AccipiterPass {
            caller: Caller {
                // A JWT of the subject `ana`, its signature the generation.
                token: AccessToken::new(format!("any.eyJzdWIiOiJhbmEifQ.{generation}")),
                standing: TokenStanding::Accepted,
                brake: BrakeShare(NonZeroU32::new(10).unwrap()),
            },
            generation: TokenGeneration::new(generation).unwrap(),
        })))
    }

    fn renewed<'a>(
        &'a self,
        session: &'a SequenceName,
        _: &'a AccipiterPass,
    ) -> ServerFuture<'a, AccipiterPass> {
        self.renewed.fetch_add(1, Ordering::SeqCst);
        self.pass(session)
    }

    fn opening<'a>(
        &'a self,
        session: &'a SequenceName,
        open: &'a str,
    ) -> ServerFuture<'a, Option<StoredOpening>> {
        Box::pin(std::future::ready(Ok(self.opening_now(session, open))))
    }

    fn keep<'a>(
        &'a self,
        session: &'a SequenceName,
        opening: StoredOpening,
    ) -> ServerFuture<'a, ()> {
        self.kept.fetch_add(1, Ordering::SeqCst);
        let mut openings = self.openings.lock().unwrap();
        let now = opening.last_used;
        keep_opening(openings.entry(session.clone()).or_default(), opening, now);
        Box::pin(std::future::ready(Ok(())))
    }

    fn change_opening<'a>(
        &'a self,
        session: &'a SequenceName,
        open: &'a str,
        change: OpeningChange,
    ) -> ServerFuture<'a, ()> {
        Box::pin(async move {
            if matches!(change, OpeningChange::Reopened { .. }) {
                let awaited = self.ends_awaited.load(Ordering::SeqCst);
                while self.records.ended.lock().unwrap().len() < awaited {
                    tokio::task::yield_now().await;
                }
            }
            self.kept.fetch_add(1, Ordering::SeqCst);
            let mut openings = self.openings.lock().unwrap();
            change_opening(openings.entry(session.clone()).or_default(), open, &change);
            Ok(())
        })
    }

    fn forget<'a>(&'a self, session: &'a SequenceName, open: &'a str) -> ServerFuture<'a, ()> {
        let mut openings = self.openings.lock().unwrap();
        let held = openings.entry(session.clone()).or_default();
        held.retain(|opening| opening.open != open);
        Box::pin(std::future::ready(Ok(())))
    }
}

/// What was recorded and counted.
#[derive(Default)]
pub(super) struct Records {
    /// Each receipt refused: the person, the request and that of Accipiter.
    pub(super) refused: Mutex<Vec<(String, String, String)>>,
    /// How each query ended.
    pub(super) ended: Mutex<Vec<QueryOutcome>>,
    /// The queries refused by a defect.
    pub(super) defective: AtomicU32,
}

impl ViewingRecords for Records {
    fn receipt_refused<'a>(
        &'a self,
        person: &'a Person,
        request_id: &'a Uuid,
        neighbor: &'a RequestIdentifier,
    ) -> RecordFuture<'a> {
        self.refused.lock().unwrap().push((
            person.subject.clone(),
            request_id.as_str().to_owned(),
            neighbor.0.clone(),
        ));
        Box::pin(std::future::ready(Ok(())))
    }

    fn query_ended(&self, outcome: QueryOutcome, _: &CallReport) {
        self.ended.lock().unwrap().push(outcome);
    }

    fn query_defective(&self, _: &Uuid, _: &RequestIdentifier) {
        self.defective.fetch_add(1, Ordering::SeqCst);
    }
}

/// The visits: each one gives the one before.
#[derive(Default)]
pub(super) struct Visited(pub(super) Mutex<Vec<(String, String)>>);

impl Visits for Visited {
    fn visit<'a>(
        &'a self,
        _: &'a Person,
        dashboard: &'a Identifier,
        publication: &'a str,
    ) -> ServerFuture<'a, Option<Instant>> {
        let mut visits = self.0.lock().unwrap();
        let before = (!visits.is_empty()).then(|| Instant::parse("2026-06-01T10:00:00Z").unwrap());
        visits.push((dashboard.as_str().to_owned(), publication.to_owned()));
        Box::pin(std::future::ready(Ok(before)))
    }
}

/// The catalog the laboratory gives, and the receipt keys it publishes.
struct OfLaboratory(Arc<dyn Accipiter>, Arc<Sessions>, OnceCell<Arc<Catalog>>);

impl CatalogOfPerson for OfLaboratory {
    fn catalog<'a>(&'a self, _: &'a Person, language: InterfaceLanguage) -> CatalogFuture<'a> {
        Box::pin(async move {
            let ask = async || {
                let pass = self.1.pass(&session()).await.map_err(|_| ())?;
                let called = self.0.catalog(&pass.caller, language).await;
                called.outcome.map(Arc::new).map_err(|_| ())
            };
            Ok(self.2.get_or_try_init(ask).await.ok().map(Arc::clone))
        })
    }

    fn changed(&self, _: &Person) {}
}

impl ReceiptKeys for OfLaboratory {
    fn fetch(&self) -> KeysFuture<'_> {
        Box::pin(async move {
            let called = self.0.receipt_keys().await;
            called.outcome.map_err(|_| KeysUnavailable)
        })
    }
}

/// The session of Ana.
pub(super) fn session() -> SequenceName {
    SequenceName::new("session/ana").unwrap()
}

/// The reader Ana.
pub(super) fn ana() -> Reader {
    Reader {
        person: Person {
            issuer: "https://id.company.example".to_owned(),
            subject: "ana".to_owned(),
        },
        role: Role::Reader,
        groups: Groups::default(),
        is_screen: false,
        language: InterfaceLanguage::English,
        session: session(),
        request_id: Uuid::parse("0190a000-0000-7000-8000-000000000001").unwrap(),
    }
}

/// Another session, of Berto.
pub(super) fn berto() -> Reader {
    Reader {
        person: Person {
            issuer: "https://id.company.example".to_owned(),
            subject: "berto".to_owned(),
        },
        session: SequenceName::new("session/berto").unwrap(),
        ..ana()
    }
}

/// The world of a test.
pub(super) struct World {
    pub(super) laboratory: Laboratory,
    pub(super) clock: Arc<ManualClock>,
    pub(super) planner: Arc<ToldPlanner>,
    pub(super) sessions: Arc<Sessions>,
    pub(super) records: Arc<Records>,
    pub(super) visits: Arc<Visited>,
    pub(super) load: Arc<ServerLoad>,
    pub(super) is_withdrawn: Arc<Mutex<bool>>,
    pub(super) capabilities: Arc<HeldCapabilities>,
    ports: ViewingPorts,
    pub(super) viewing: ServedViewing,
}

/// When a test starts: 2026-06-30T12:00:30.25Z.
const START: WallTime = WallTime::from_unix_nanoseconds(1_782_820_830_250_000_000);

/// What calls `laboratory`, on the clock of the system.
fn client_of(laboratory: &Laboratory) -> Arc<dyn Accipiter> {
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let http = HttpClient::new(Arc::clone(&clock)).unwrap();
    let randomness = Arc::new(SystemRandomness);
    let client = AccipiterClient::new(&laboratory.address, http, clock, randomness);
    Arc::new(client)
}

/// The maximums of a server that holds ten requests.
fn of_ten_requests() -> Maximums {
    Maximums {
        requests: 10,
        ..Maximums::default()
    }
}

impl World {
    /// A server over a new laboratory, at 30.25 seconds of a minute.
    pub(super) fn new() -> Self {
        let laboratory = Laboratory::start();
        let accipiter = client_of(&laboratory);
        let clock = Arc::new(ManualClock::new(START));
        let port: Arc<dyn Clock> = clock.clone();
        let sessions = Arc::new(Sessions::default());
        let given = (Arc::clone(&accipiter), Arc::clone(&sessions));
        let of_laboratory = || OfLaboratory(given.0.clone(), given.1.clone(), OnceCell::new());
        let keyring = ReceiptKeyring::new(Arc::new(of_laboratory()), Arc::clone(&port));
        let workers = FingerprintWorkers::half_of_the_cores();
        let queues = PersonQueues::new(Arc::clone(&port), |_| NonZeroU32::MIN, |_| {});
        let (planner, records) = (Arc::<ToldPlanner>::default(), Arc::clone(&sessions.records));
        let (visits, is_withdrawn) = (Arc::<Visited>::default(), Arc::<Mutex<bool>>::default());
        let load = Arc::new(ServerLoad::new(of_ten_requests(), |_| {}));
        let capabilities = HeldCapabilities::new(Arc::clone(&accipiter), Arc::clone(&port));
        let capabilities = Arc::new(capabilities);
        let ports = ViewingPorts {
            capabilities: Arc::clone(&capabilities),
            catalogs: Arc::new(of_laboratory()),
            delivery: Arc::new(Delivery),
            planner: planner.clone(),
            receipts: Arc::new(ReceiptChecker::new(Arc::new(keyring), workers)),
            calculations: Arc::new(ExactCalculations::new()),
            records: records.clone(),
            dashboards: Arc::new(Published {
                definition: Arc::new(definition()),
                is_withdrawn: Arc::clone(&is_withdrawn),
            }),
            sessions: sessions.clone(),
            visits: visits.clone(),
            queues: Arc::new(queues),
            load: Arc::clone(&load),
            // Over what a test of something else asks at once.
            panel_calls: 100,
            clock: port,
            randomness: Arc::new(SystemRandomness),
            accipiter,
        };
        Self {
            laboratory,
            clock,
            planner,
            sessions,
            records,
            visits,
            load,
            is_withdrawn,
            capabilities,
            viewing: ServedViewing::new(ports.clone()),
            ports,
        }
    }

    /// Lets each person have `most` calls at once.
    pub(super) fn most_calls(&mut self, most: usize) {
        self.ports.panel_calls = most;
        self.viewing = self.another_server();
    }

    /// Refuses every stream in the middle from now on.
    pub(super) fn refuse_streams(&mut self) {
        let checks = Arc::clone(&self.ports.receipts);
        self.ports.receipts = Arc::new(RefusingStreams(checks));
        self.viewing = self.another_server();
    }

    /// Another server of the same installation: nothing in memory in common.
    pub(super) fn another_server(&self) -> ServedViewing {
        ServedViewing::new(self.ports.clone())
    }

    /// Opens the dashboard for `reader`.
    pub(super) async fn opened(&self, reader: &Reader) -> OpeningDocument {
        self.viewing.open(reader, sales()).await.unwrap()
    }

    /// Accepts the call `name` of Ana on `open`, from a computer, that asks `asks`.
    pub(super) async fn call(
        &self,
        name: &str,
        open: &str,
        asks: &str,
    ) -> Result<AcceptedCall, ViewingFailure> {
        let request = request(open, "computer", asks, "");
        let name = CallName::new(name).unwrap();
        self.viewing.call(&ana(), name, request).await
    }

    /// Moves the clock by `duration`, once everything that is ready ran.
    pub(super) async fn passes(&self, duration: Duration) {
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
        self.clock.advance(duration);
    }
}

/// Opening `d_sales` as its author left it, on a computer.
pub(super) fn sales() -> OpenRequest {
    OpenRequest {
        dashboard: Identifier::parse("d_sales").unwrap(),
        version: None,
        view: None,
        screen: PanelRequestScreen::Computer,
        as_of: None,
    }
}
