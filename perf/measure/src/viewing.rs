//! What the server adds to a query (PRF-1.5): Dashboard B asked whole in one call, as the browser asks
//! it, through the reading of its request, the planner, the queue of the person, the client of
//! Accipiter, the check of each receipt and the writing of the answers. The laboratory answers in 0 ms.
//!
//! Each call is of another person, with their session open and their catalog read, as it is when a
//! dashboard is updated: Accipiter bounds the queries of a person in a minute, and to wait for it is
//! not a cost of Ceyx.

use std::error::Error;
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use ceyx_accipiter_client::AccipiterClient;
use ceyx_clock_and_randomness::{Clock, SystemClock};
use ceyx_context_calculations::ExactCalculations;
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, Identifier, MaxDepth, MaxDocumentBytes,
    ReadDocument, read_document,
};
use ceyx_contracts::frames::{Frame, FrameKind};
use ceyx_contracts::generated::{
    Identity, PanelRequestScreen, Uuid, read_dashboard, read_panel_request,
};
use ceyx_crypto::SystemRandomness;
use ceyx_delivery::{CATALOG_BYTES, CATALOG_RECHECK, Delivery, HeldCatalogs};
use ceyx_http_client::HttpClient;
use ceyx_limits::{Maximums, PersonQueues, ServerLoad};
use ceyx_perf_fixtures::dashboards::Dashboard;
use ceyx_planner::QueryPlanner;
use ceyx_receipt_check::{FingerprintWorkers, ReceiptChecker, ReceiptKeyring};
use ceyx_roles::{Groups, Person, Role};
use ceyx_storage::sequence::SequenceName;
use ceyx_text::collation::InterfaceLanguage;
use ceyx_text::normalization::is_nfc;
use ceyx_viewing::{
    CallName, FrameSink, HeldCapabilities, OpenRequest, Reader, Sent, ServedViewing, SinkFuture,
    StoredDashboard, Viewing, ViewingPorts,
};
use serde_json::{Value, json};

use crate::server::InMemory;
use crate::statistics::percentile_95;

/// The answers whose percentile is the value of a run (PRF-1.5).
const ANSWERS: usize = 1_000;

/// An error that crosses threads.
type Fault = Box<dyn Error + Send + Sync>;

/// The version of the contracts written and read.
const VERSION: &str = "1.0.0";

/// What a browser receives of a call: when each answer came, and whether it holds its figures.
struct Browser {
    /// When the request had arrived whole.
    received: Instant,
    /// The time of each answer.
    answers: Mutex<Vec<(Duration, bool)>>,
}

impl FrameSink for Browser {
    fn send(&self, frame: Frame) -> SinkFuture<'_> {
        let kind = frame.kind();
        let payload = frame.into_payload();
        if matches!(kind, FrameKind::Result | FrameKind::Tail) {
            let taken = self.received.elapsed();
            let is_ready = payload
                .windows(READY.len())
                .any(|bytes| bytes == READY.as_bytes());
            let mut answers = self.answers.lock().unwrap_or_else(PoisonError::into_inner);
            answers.push((taken, is_ready));
        }
        Box::pin(std::future::ready(Sent::Queued))
    }
}

/// What an answer with its figures says.
const READY: &str = "\"state\":\"ready\"";

/// `value` read as the contract `name`.
fn document(value: &[u8], name: ContractName) -> Result<ReadDocument, Fault> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(2_000_000).ok_or("no limit")?,
        depth: MaxDepth::new(32).ok_or("no limit")?,
    };
    let versions = [ContractVersion::parse(VERSION).ok_or("no version")?];
    read_document(value, name, &versions, limits, &is_nfc)
        .map_err(|refused| format!("{refused:?}").into())
}

/// The reader number `number`.
fn reader(number: usize) -> Result<Reader, Fault> {
    let subject = format!("person-{number}");
    let session = SequenceName::new(&format!("sessions/{subject}"));
    Ok(Reader {
        person: Person {
            issuer: "https://id.company.example".to_owned(),
            subject,
        },
        role: Role::Reader,
        groups: Groups::default(),
        is_screen: false,
        language: InterfaceLanguage::English,
        session: session.map_err(|failure| format!("{failure:?}"))?,
        request_id: Uuid::parse("0190a000-0000-7000-8000-000000000001").ok_or("no uuid")?,
    })
}

/// The server over the laboratory at `port`, and Dashboard B.
fn server(port: u16) -> Result<(ServedViewing, Value), Fault> {
    let definition = Dashboard::B.definition();
    let read = document(definition.to_string().as_bytes(), ContractName::Dashboard)?;
    let read = read_dashboard(&read).map_err(|refused| format!("{refused:?}"))?;
    let version = format!("sha256:{}", "0".repeat(64));
    let dashboard = StoredDashboard {
        version: Identity::parse(&version).ok_or("no identity")?,
        definition: Arc::new(read),
    };
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let randomness = Arc::new(SystemRandomness);
    let http = HttpClient::new(Arc::clone(&clock)).map_err(|_| "no client of HTTP")?;
    let address = format!("http://localhost:{port}");
    let client = AccipiterClient::new(&address, http, Arc::clone(&clock), randomness.clone());
    let accipiter: Arc<dyn ceyx_accipiter_client::Accipiter> = Arc::new(client);
    let server = Arc::new(InMemory::new(Arc::clone(&accipiter), dashboard));
    let keyring = ReceiptKeyring::new(server.clone(), Arc::clone(&clock));
    let workers = FingerprintWorkers::half_of_the_cores();
    let queues = PersonQueues::new(Arc::clone(&clock), |_| NonZeroU32::MIN, |_| {});
    let catalogs = HeldCatalogs::new(
        server.clone(),
        Arc::clone(&clock),
        CATALOG_BYTES,
        CATALOG_RECHECK,
    );
    let viewing = ServedViewing::new(ViewingPorts {
        capabilities: Arc::new(HeldCapabilities::new(
            Arc::clone(&accipiter),
            Arc::clone(&clock),
        )),
        accipiter,
        catalogs: Arc::new(catalogs),
        delivery: Arc::new(Delivery),
        planner: Arc::new(QueryPlanner::new()),
        receipts: Arc::new(ReceiptChecker::new(Arc::new(keyring), workers)),
        calculations: Arc::new(ExactCalculations::new()),
        records: server.clone(),
        dashboards: server.clone(),
        sessions: server.clone(),
        visits: server,
        queues: Arc::new(queues),
        load: Arc::new(ServerLoad::new(Maximums::default(), |_| {})),
        panel_calls: 2,
        clock,
        randomness,
    });
    Ok((viewing, definition))
}

/// The times of the answers of one call of the person `number`, who opened the dashboard before.
async fn call(
    viewing: &ServedViewing,
    definition: &Value,
    number: usize,
) -> Result<Vec<Duration>, Fault> {
    let reader = reader(number)?;
    let id = definition["id"].as_str().and_then(Identifier::parse);
    let request = OpenRequest {
        dashboard: id.ok_or("no dashboard")?,
        version: None,
        view: None,
        screen: PanelRequestScreen::Computer,
        as_of: None,
    };
    let opened = viewing.open(&reader, request).await;
    let opened = opened.map_err(|failure| format!("{failure:?}"))?;
    let panels = definition["panels"].as_array().ok_or("no panels")?;
    let asks: Vec<Value> = panels
        .iter()
        .map(|panel| {
            json!({"ask": panel["id"], "panel": panel["id"], "part": "values", "sequence": 1})
        })
        .collect();
    let state = json!({
        "contract": "ceyx.view_state", "contract_version": VERSION,
        "dashboard": definition["id"], "form": "differences",
    });
    let request = json!({
        "contract": "ceyx.panel_request", "contract_version": VERSION,
        "dashboard": definition["id"], "open": opened.open,
        "version": opened.version.as_str(), "screen": "computer",
        "view": {"state": state}, "asks": asks,
    })
    .to_string();
    let browser = Browser {
        received: Instant::now(),
        answers: Mutex::default(),
    };
    let read = document(request.as_bytes(), ContractName::PanelRequest)?;
    let read = read_panel_request(&read).map_err(|refused| format!("{refused:?}"))?;
    let name = CallName::new("measure").ok_or("no name")?;
    let accepted = viewing.call(&reader, name, read).await;
    let accepted = accepted.map_err(|failure| format!("{failure:?}"))?;
    accepted.run(&browser).await;
    let answers = browser.answers.into_inner();
    let answers = answers.unwrap_or_else(PoisonError::into_inner);
    let ready = answers.iter().filter(|(_, is_ready)| *is_ready).count();
    if ready != panels.len() {
        return Err(format!("{ready} of {} panels had their figures", panels.len()).into());
    }
    Ok(answers.into_iter().map(|(taken, _)| taken).collect())
}

/// The value of each of `count` runs over the laboratory at `port`, after one that warms the
/// connections and is not one of them.
///
/// # Errors
///
/// What kept a dashboard from being shown whole: a time without its figures is no measure.
pub(crate) fn runs(port: u16, count: usize) -> Result<Vec<Duration>, Fault> {
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(async {
        let (viewing, definition) = server(port)?;
        let (mut runs, mut number) = (Vec::new(), 0);
        for _ in 0..=count {
            let mut answers = Vec::new();
            while answers.len() < ANSWERS {
                number += 1;
                answers.extend(call(&viewing, &definition, number).await?);
            }
            runs.push(percentile_95(answers));
        }
        runs.remove(0);
        Ok(runs)
    })
}
