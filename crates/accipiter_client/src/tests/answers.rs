//! The good answer of each call.

use std::num::NonZeroU32;
use std::time::Duration;

use ceyx_contracts::document::{AccipiterValue, Node};
use ceyx_contracts::generated::{OpeningSessionKind, PanelResultElementType};
use ceyx_text::collation::InterfaceLanguage;

use super::scripted::Scripted;
use super::support::{
    MONTHS, QUESTION, ana, ask, caller, client, neighbor, of_ceyx, opening, query, session, started,
};
use crate::document::{field, list, object, text};
use crate::{
    Accipiter, CatalogItemKind, Changed, JsonResult, News, PermissionScope, QueryAnswer,
    RequestIdentifier, ResultFormat, Retries, SessionMoment, SessionOpening, SessionTicket,
    ValuesRequest,
};

/// The end of an Arrow stream: a message without a body and without a length.
const END_OF_STREAM: [u8; 8] = [0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0];

/// The result `answer`, which is whole.
fn whole(answer: QueryAnswer) -> JsonResult {
    match answer {
        QueryAnswer::Json(result) => result,
        QueryAnswer::Arrow(stream) => panic!("not in json: {stream:?}"),
    }
}

#[tokio::test]
async fn adm_4_1_ready_says_only_that_accipiter_can_be_reached() {
    let (laboratory, client, _) = started();
    assert_eq!(client.ready().await.outcome, Ok(()));
    laboratory.case(r#"{"not_ready":true}"#).await;
    let failure = of_ceyx(client.ready().await);
    assert_eq!(failure.code_text(), "CYX_ADM_NEIGHBOR_UNAVAILABLE");
}

#[tokio::test]
async fn prf_4_8_the_receipt_keys_are_given_as_published() {
    let (laboratory, client, _) = started();
    let keys = client.receipt_keys().await.outcome.unwrap();
    let document = object(&keys).unwrap();
    assert_eq!(list(&document, "keys").unwrap().len(), 1);
    laboratory.fails("receiptKeys", r#""unreachable""#).await;
    let failure = of_ceyx(client.receipt_keys().await);
    assert_eq!(failure.code_text(), "CYX_RCT_KEYS_UNAVAILABLE");
    assert_eq!(failure.retry_after_seconds().unwrap().get(), 30);
}

#[tokio::test]
async fn adm_4_1_the_capabilities_are_those_of_the_person() {
    let (laboratory, client, _) = started();
    laboratory
        .case(r#"{"limits":{"requests_per_minute":7,"concurrent_requests":3}}"#)
        .await;
    let read = client.capabilities(&ana()).await.outcome.unwrap();
    assert_eq!(read.version, "0.9.0");
    assert!(read.functions.contains("sessionNews"));
    assert_eq!(read.requests_at_once, NonZeroU32::new(3).unwrap());
    assert_eq!(read.requests_per_minute, NonZeroU32::new(7).unwrap());
    assert_eq!(read.interactive.time_limit, Duration::from_secs(30));
    assert_eq!(read.interactive.longest_wait, Duration::from_secs(10));
    assert_eq!(read.longest_session, Duration::from_hours(24));
    assert_eq!(text(&read.as_read, "lane"), Some("screen"));
}

#[tokio::test]
async fn adm_4_1_a_later_accipiter_is_read_as_the_highest_tested() {
    let (laboratory, client, _) = started();
    let news = r#"{"nobody_knows":[null,1.5],"contract_version":"1.7.0"}"#;
    laboratory
        .case(&format!(
            r#"{{"accipiter_version":"0.99.0","members":{{"capabilities":{news},
            "getCatalog":{news},"openSession":{news},"sessionNews":{news},"fieldValues":{news}}}}}"#
        ))
        .await;
    let (ticket, capabilities) = session(&client, &ana()).await;
    assert_eq!(capabilities.version, "0.99.0");
    assert!(field(&capabilities.as_read, "nobody_knows").is_some());
    let language = InterfaceLanguage::Spanish;
    assert!(client.catalog(&ana(), language).await.outcome.is_ok());
    assert!(client.news(&ana(), &ticket).await.outcome.is_ok());
}

#[tokio::test]
async fn con_6_8_the_catalog_has_the_fields_then_the_metrics_of_the_person() {
    let (laboratory, client, _) = started();
    let language = InterfaceLanguage::English;
    let catalog = client.catalog(&ana(), language).await.outcome.unwrap();
    assert!(catalog.identity.version.starts_with("acc-cat1:"));
    assert_eq!(catalog.identity.permissions, PermissionScope::PersonOnly);
    let first_metric = catalog
        .items
        .iter()
        .position(|item| item.kind == CatalogItemKind::Metric);
    let (fields, metrics) = catalog.items.split_at(first_metric.unwrap());
    assert!(
        fields
            .iter()
            .all(|item| item.kind == CatalogItemKind::Field)
    );
    assert!(
        metrics
            .iter()
            .all(|item| item.kind == CatalogItemKind::Metric)
    );
    assert!(
        fields
            .iter()
            .any(|item| item.reference == "sales.order_date")
    );
    let amount = metrics.iter().find(|item| item.reference == "amount_01");
    assert!(amount.unwrap().label.is_some());
    assert_eq!(field(&catalog.as_read, "metrics"), None);
    let dataset = &list(&catalog.as_read, "datasets").unwrap()[0];
    assert_eq!(field(dataset, "fields"), None);
    laboratory
        .case(r#"{"people":{"ana":{"hidden":["amount_01"]}}}"#)
        .await;
    let other = client.catalog(&ana(), language).await.outcome.unwrap();
    assert!(other.items.iter().all(|item| item.reference != "amount_01"));
    assert_ne!(other.identity, catalog.identity);
}

#[tokio::test]
async fn con_9_12_a_session_is_opened_and_described_in_utc() {
    let (laboratory, client, _) = started();
    let asked = "2026-06-30T16:00:00.123456Z";
    let called = client.open_session(&ana(), &opening(asked)).await;
    let opened = called.outcome.unwrap();
    assert_eq!(opened.description.reference_time.as_str(), asked);
    assert_eq!(opened.description.kind, OpeningSessionKind::Current);
    assert_eq!(opened.description.time_zone, "America/La_Paz");
    assert!(!opened.description.expiry_shortened);
    assert!(!opened.identifier.0.is_empty() && !opened.model.is_empty());
    let news = client.news(&ana(), &opened.ticket).await.outcome;
    let same = News {
        changed: Changed::default(),
        usable: true,
    };
    assert_eq!(news, Ok(same));
    laboratory.case(r#"{"manifest_id":"another"}"#).await;
    let news = client.news(&ana(), &opened.ticket).await.outcome.unwrap();
    let data = Changed {
        data: true,
        model: false,
    };
    assert_eq!(news.changed, data);
    laboratory.case(r#"{"model":"another"}"#).await;
    let news = client.news(&ana(), &opened.ticket).await.outcome.unwrap();
    assert!(news.changed.model && !news.changed.data && news.usable);
}

#[tokio::test]
async fn con_9_15_a_session_of_another_publication_and_time_zone_is_asked_as_one() {
    let answer = r#"{"contract":"accipiter.error","contract_version":"1.0.0","code":"ACC_SES_PUBLICATION_NOT_AVAILABLE","class":"gone","source":"accipiter","message":"Any.","request_id":"r1"}"#;
    let mut accipiter = Scripted::start(vec![(410, "", answer.to_owned())]).await;
    let (client, _) = client(&accipiter.address);
    let SessionOpening::Current(moment) = opening("2026-06-30T16:00:00Z") else {
        panic!("a moment");
    };
    let past = SessionOpening::Of {
        publication: "m-1".to_owned(),
        moment: SessionMoment {
            time_zone: Some("UTC".to_owned()),
            life: Some(Duration::from_hours(24)),
            ..moment
        },
    };
    let error = neighbor(client.open_session(&ana(), &past).await);
    assert_eq!(error.upstream.code, "ACC_SES_PUBLICATION_NOT_AVAILABLE");
    let request = accipiter.request().await;
    let body = r#"{"duration_seconds":86400,"manifest_id":"m-1","reference_time":"2026-06-30T16:00:00Z","time_zone":"UTC"}"#;
    assert!(request.ends_with(body), "{request}");
}

#[tokio::test]
async fn dsh_7_7_a_session_of_a_past_instant_is_asked_by_that_instant() {
    let answer = r#"{"contract":"accipiter.error","contract_version":"1.0.0","code":"ACC_SES_PUBLICATION_NOT_AVAILABLE","class":"gone","source":"accipiter","message":"Any.","request_id":"r1"}"#;
    let mut accipiter = Scripted::start(vec![(410, "", answer.to_owned())]).await;
    let (client, _) = client(&accipiter.address);
    let SessionOpening::Current(moment) = opening("2026-06-30T16:00:00Z") else {
        panic!("a moment");
    };
    let at = moment.reference_time.clone();
    let past = SessionOpening::At { at, moment };
    neighbor(client.open_session(&ana(), &past).await);
    let request = accipiter.request().await;
    let body = r#"{"at":"2026-06-30T16:00:00Z","reference_time":"2026-06-30T16:00:00Z"}"#;
    assert!(request.ends_with(body), "{request}");
}

#[tokio::test]
async fn con_10_2_a_result_in_json_comes_whole_with_its_receipt() {
    let (_laboratory, client, _) = started();
    let session = session(&client, &ana()).await;
    let called = ask(&client, &session).await;
    assert_eq!(called.report.retries, Retries::default());
    let result = whole(called.outcome.unwrap());
    assert_eq!(result.columns.len(), 1);
    assert_eq!(
        result.columns[0].form.r#type,
        PanelResultElementType::Decimal
    );
    assert!(matches!(result.rows[0][0], AccipiterValue::Text(_)));
    let receipt = client.receipt(&ana(), &result.request_id).await;
    assert_eq!(receipt.outcome, Ok(Some(result.receipt)));
}

#[tokio::test]
async fn con_32_2_a_result_in_arrow_comes_as_accipiter_sends_it() {
    let (_laboratory, client, _) = started();
    let (ticket, capabilities) = session(&client, &ana()).await;
    let query = query(MONTHS, ResultFormat::Arrow);
    let called = client.query(&ana(), &ticket, &capabilities, &query).await;
    let QueryAnswer::Arrow(mut stream) = called.outcome.unwrap() else {
        panic!("not in arrow");
    };
    let mut bytes = Vec::new();
    while let Some(next) = stream.bytes.next().await.unwrap() {
        bytes.extend(next);
    }
    assert!(bytes.ends_with(&END_OF_STREAM));
    assert_eq!(stream.bytes.next().await, Ok(None));
    let receipt = client.receipt(&ana(), &stream.request_id).await;
    assert!(receipt.outcome.unwrap().is_some());
}

#[tokio::test]
async fn con_9_14_the_values_of_a_field_are_a_result_in_json() {
    let (_laboratory, client, _) = started();
    let (ticket, capabilities) = session(&client, &ana()).await;
    let language = InterfaceLanguage::English;
    let catalog = client.catalog(&ana(), language).await.outcome.unwrap();
    let is_text = |item: &&crate::CatalogItem| {
        let kind = field(&item.as_read, "type").and_then(|form| text(form, "kind"));
        item.kind == CatalogItemKind::Field && kind == Some("text")
    };
    let field = &catalog.items.iter().find(is_text).unwrap().reference;
    // As many as were asked for may be cut; fewer are all there are.
    for (limit, is_cut) in [(2, true), (1_000, false)] {
        let body = format!(r#"{{"field":"{field}","limit":{limit}}}"#);
        let values = ValuesRequest {
            body: object(body.as_bytes()).unwrap(),
        };
        let called = client.values(&ana(), &ticket, &capabilities, &values).await;
        let offered = called.outcome.unwrap();
        let (columns, rows) = (&offered.result.columns, &offered.result.rows);
        assert_eq!((columns.len(), rows.len() == limit), (1, is_cut));
        assert_eq!(offered.may_have_more, is_cut);
    }
}

#[tokio::test]
async fn rct_2_7_a_receipt_that_does_not_exist_is_none() {
    let (_laboratory, client, _) = started();
    let nobody = RequestIdentifier("0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b".to_owned());
    assert_eq!(client.receipt(&ana(), &nobody).await.outcome, Ok(None));
    let hostile = RequestIdentifier("../query?a=b".to_owned());
    let failure = of_ceyx(client.receipt(&ana(), &hostile).await);
    assert_eq!(failure.code_text(), "CYX_INTERNAL");
}

#[tokio::test]
async fn rct_4_4_the_summary_of_a_session_is_the_signed_text() {
    let answers = vec![
        (
            200,
            "content-type: application/jose\r\n",
            "a.b.c".to_owned(),
        ),
        (200, "", "not a receipt".to_owned()),
    ];
    let mut accipiter = Scripted::start(answers).await;
    let (client, _) = client(&accipiter.address);
    let ticket = SessionTicket::new("a-ticket".to_owned());
    let summary = client.session_summary(&caller("a-token"), &ticket).await;
    assert_eq!(summary.outcome.unwrap().0, "a.b.c");
    let request = accipiter.request().await;
    let first = "GET /v1/sessions/current/summary HTTP/1.1\r\n";
    assert!(request.starts_with(first), "{request}");
    assert!(request.contains("authorization: Bearer a-token\r\n"));
    assert!(request.contains("accipiter-session: a-ticket\r\n"));
    let failure = of_ceyx(client.session_summary(&caller("a-token"), &ticket).await);
    assert_eq!(failure.code_text(), "CYX_ADM_NEIGHBOR_UNAVAILABLE");
}

#[tokio::test]
async fn con_9_5_a_request_is_cancelled_and_one_that_ended_is_no_failure() {
    let (laboratory, client, _) = started();
    let session = session(&client, &ana()).await;
    laboratory.fails("query", r#"{"slow":3600000}"#).await;
    let cancelling = async {
        let running = RequestIdentifier(laboratory.running().await);
        client.cancel(&ana(), &running).await.outcome.unwrap();
        running
    };
    let (called, running) = tokio::join!(ask(&client, &session), cancelling);
    assert_eq!(neighbor(called).upstream.code, "ACC_REC_CANCELLED");
    assert_eq!(client.cancel(&ana(), &running).await.outcome, Ok(()));
    let nobody = RequestIdentifier("0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b".to_owned());
    assert_eq!(client.cancel(&ana(), &nobody).await.outcome, Ok(()));
}

#[tokio::test]
async fn con_10_2_the_format_of_a_query_is_written_in_its_body_once() {
    let error = r#"{"contract":"accipiter.error"}"#;
    let mut accipiter = Scripted::start(vec![(500, "", error.to_owned())]).await;
    let (client, _) = client(&accipiter.address);
    let (_laboratory, other, _) = started();
    let (ticket, capabilities) = session(&other, &ana()).await;
    let mut asked = query(QUESTION, ResultFormat::Arrow);
    if let Node::Object(members) = &mut asked.body {
        let json = Node::Text("json".to_owned());
        members.push(("result_format".to_owned(), json));
    }
    let called = client.query(&ana(), &ticket, &capabilities, &asked).await;
    assert!(called.outcome.is_err());
    let request = accipiter.request().await;
    assert_eq!(request.matches("result_format").count(), 1);
    assert!(request.contains(r#""result_format":"arrow""#));
}
