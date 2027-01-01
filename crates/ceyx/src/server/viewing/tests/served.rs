//! A dashboard opened and its panels asked through the server, with the test implementation of
//! Accipiter.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_clock_and_randomness::{SystemClock, within};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, read_document,
};
use ceyx_contracts::frames::{Frame, FrameKind};
use ceyx_contracts::generated::{PanelRequestDocument, read_panel_request};
use ceyx_sign_in::accipiter_token::TokenAcceptance;
use ceyx_viewing::{AcceptedCall, CallName, FrameSink, Sent, SinkFuture, Viewing};

use super::laboratory::Laboratory;
use super::{SALES, Site, dashboard};
use crate::server::tests::folder;
use crate::server::tests::library::{ADMINISTRATORS, block_on};
use crate::server::tests::read_only::{Faulty, faulty_server};
use crate::server::viewing::works::end_calls;

/// A site whose store refuses what the test says, and that store.
pub(super) fn faulty_site(name: &str) -> (Site, Arc<Faulty>) {
    let folder = folder(name);
    let started = std::thread::spawn(move || faulty_server(&folder, ADMINISTRATORS));
    let (server, cookie, store) = started.join().unwrap();
    (Site::of(server, cookie), store)
}

/// The two cards of the dashboard.
const CARDS: [&str; 2] = ["p_kpi_01", "p_kpi_02"];

/// What a browser received of a call.
#[derive(Default)]
pub(super) struct Received(pub(super) Mutex<Vec<(FrameKind, String)>>);

impl FrameSink for Received {
    fn send(&self, frame: Frame) -> SinkFuture<'_> {
        let kind = frame.kind();
        let payload = String::from_utf8_lossy(&frame.into_payload()).into_owned();
        self.0.lock().unwrap().push((kind, payload));
        Box::pin(std::future::ready(Sent::Queued))
    }
}

impl Received {
    /// Waits for the end of the call.
    pub(super) async fn whole(&self) {
        let is_end = |(kind, _): &(FrameKind, String)| *kind == FrameKind::End;
        while !self.0.lock().unwrap().iter().any(is_end) {
            tokio::task::yield_now().await;
        }
    }
}

/// The value of the member `name` of the JSON text `text`, a text.
pub(super) fn member(text: &str, name: &str) -> String {
    let (_, rest) = text.split_once(&format!("\"{name}\":\"")).unwrap();
    rest.split('"').next().unwrap().to_owned()
}

/// The request of the cards `panels` of the opening `opened`.
fn request(opened: &str, panels: &[&str]) -> PanelRequestDocument {
    let (open, version) = (member(opened, "open"), member(opened, "version"));
    let ask = |panel: &&str| {
        format!(r#"{{"ask":"{panel}","panel":"{panel}","part":"values","sequence":1}}"#)
    };
    let text = format!(
        r#"{{"asks":[{}],"contract":"ceyx.panel_request","contract_version":"1.0.0","dashboard":"{SALES}","open":"{open}","screen":"computer","version":"{version}","view":{{"state":{{"contract":"ceyx.view_state","contract_version":"1.0.0","dashboard":"{SALES}","form":"differences"}}}}}}"#,
        panels.iter().map(ask).collect::<Vec<_>>().join(",")
    );
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(1 << 20).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let read = read_document(
        text.as_bytes(),
        ContractName::PanelRequest,
        &versions,
        limits,
        &|_| true,
    );
    read_panel_request(&read.unwrap()).unwrap()
}

/// A site over `laboratory` with the dashboard published, opened: the answer.
async fn opened(name: &str, laboratory: &Laboratory) -> (Site, String) {
    opened_in(Site::with(&folder(name), laboratory.client()).await).await
}

/// The dashboard published in `site` and opened: the answer.
pub(super) async fn opened_in(site: Site) -> (Site, String) {
    site.token(TokenAcceptance::Accepted).await;
    site.publish(&dashboard("Sales")).await;
    let body = format!(r#"{{"dashboard":"{SALES}","screen":"computer"}}"#);
    let opened = site.post("/api/v1/opens", &body).await;
    assert!(opened.contains("\"contract\":\"ceyx.opening\""), "{opened}");
    (site, opened)
}

/// The call of the cards `panels` of `opened`.
pub(super) async fn call(site: &Site, opened: &str, panels: &[&str]) -> AcceptedCall {
    let viewing = site.server.shared.viewing.viewing().unwrap();
    let name = CallName::new("call-1").unwrap();
    let accepted = viewing
        .call(&site.reader(), name, request(opened, panels))
        .await;
    accepted.unwrap_or_else(|failure| panic!("{failure:?}"))
}

#[test]
fn con_9_10_con_10_1_a_dashboard_opened_through_the_door_answers_its_cards_with_their_receipts() {
    let laboratory = Laboratory::start();
    block_on(async {
        let (site, opened) = opened("viewing-served", &laboratory).await;
        assert!(!opened.contains("ticket"), "SGN-5.6: {opened}");
        let received = Received::default();
        call(&site, &opened, &CARDS).await.run(&received).await;
        let frames = received.0.into_inner().unwrap();
        let kinds: Vec<FrameKind> = frames.iter().map(|(kind, _)| *kind).collect();
        assert_eq!(
            kinds,
            [FrameKind::Result, FrameKind::Result, FrameKind::End]
        );
        for (_, answer) in &frames[..2] {
            assert!(answer.contains("\"state\":\"ready\""), "{answer}");
            assert!(answer.contains("\"receipts\":[{"), "{answer}");
        }
        // Its version is the one the capabilities stated (CON-67.5).
        assert_eq!(site.server.shared.viewing.version(), "0.9.0");
    });
}

#[test]
fn con_14_6_the_end_of_a_session_ends_its_calls_and_cancels_in_accipiter() {
    let laboratory = Laboratory::start();
    block_on(async {
        let (site, opened) = opened("viewing-ended", &laboratory).await;
        laboratory
            .case(r#"{"failures":[{"operation":"query","fault":{"slow":600000}}]}"#)
            .await;
        let received = Received::default();
        let accepted = call(&site, &opened, &CARDS).await;
        let shared = site.server.shared;
        let ending = async {
            while !laboratory.seen().await.contains("\"query\":{\"") {
                tokio::task::yield_now().await;
            }
            end_calls(shared).await;
            assert_eq!(
                shared.viewing.viewing().unwrap().sessions_in_course().len(),
                1
            );
            let ports = site.ports();
            ceyx_web_door::admin::AdminSessions::end_session(&ports, &site.session())
                .await
                .unwrap();
            end_calls(shared).await;
        };
        let limit = Duration::from_secs(20);
        let work = async { tokio::join!(accepted.run(&received), ending) };
        within(&SystemClock, limit, work).await.expect("it ends");
        let viewing = shared.viewing.viewing().unwrap();
        assert!(viewing.sessions_in_course().is_empty());
        // Accipiter sees that nobody waits for them.
        while !laboratory.seen().await.contains("\"cancelled\":{\"") {
            tokio::task::yield_now().await;
        }
    });
}
