//! Reading the documents of Accipiter, those it publishes as examples among them.

use ceyx_contracts::document::{AccipiterNumber, AccipiterValue};
use ceyx_contracts::generated::{PanelResultElementPrecision, PanelResultElementPrecisionText};
use ceyx_text::collation::InterfaceLanguage;

use super::scripted::{Scripted, with};
use super::support::{ana, assert_unavailable, client, neighbor, of_ceyx};
use crate::capabilities::read_capabilities;
use crate::catalog::CatalogPages;
use crate::instants::in_utc;
use crate::result::{read_result, read_values};
use crate::session::{read_news, read_session};
use crate::{Accipiter, CatalogItem};

/// The example of `accipiter.capabilities` that Accipiter 0.9.0 publishes.
const CAPABILITIES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../perf/laboratory/accipiter/capabilities.json"
));

/// The example of `accipiter.catalog` that Accipiter 0.8.0 and 0.9.0 publish.
const CATALOG: &str = r#"{"contract":"accipiter.catalog","contract_version":"1.0.0","catalog_version":"acc-cat1:4f2a4f2a4f2a4f2a4f2a4f2a4f2a4f2a4f2a4f2a4f2a4f2a4f2a4f2a4f2a4f2a","model":"mh-4f2a","language":"und","datasets":[{"reference":"ZONES","label":"Zone","description":"Distribution zones","fields":[{"reference":"ZONES.NAME","label":"Name","description":"Name of the zone","type":{"kind":"text"},"is_time":false,"grains":[]}]}],"metrics":[{"reference":"ENERGY","description":"Billed energy","type":{"kind":"decimal","precision":18,"scale":2},"kind":"base","reachable_datasets":["ZONES"]}]}"#;

/// The example of `accipiter.session` that they publish, with a ticket.
const SESSION: &str = r#"{"contract":"accipiter.session","contract_version":"1.0.0","session_id":"0193a1b0-1111-7222-8333-444455556666","kind":"current","model":"mh-4f2a","manifest_id":"m-2026-11-28-01","published_at":"2026-11-28T06:00:00Z","reference_time":"2026-11-28T08:00:00.000000-04:00","time_zone":"America/La_Paz","expires_at":"2026-11-28T20:00:00Z","expiry_shortened":false,"has_live_tables":false,"ticket":"a.b.c"}"#;

/// The example of `accipiter.result` that they publish.
const RESULT: &str = r#"{"contract":"accipiter.result","contract_version":"1.1.0","request_id":"0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b","columns":[{"name":"zone","type":"text","nullable":false},{"name":"energy_kwh","type":"decimal","nullable":true,"precision":18,"scale":2}],"rows":[["North","1250000.50"],["South","987654.00"]],"receipt":"eyJhbGciOiJFZERTQSJ9.e30.c2ln"}"#;

#[test]
fn con_9_12_test_case_41_an_instant_with_an_offset_is_written_in_utc_with_its_fraction() {
    for (given, expected) in [
        (
            "2026-06-30T18:00:00.123456+02:00",
            "2026-06-30T16:00:00.123456Z",
        ),
        ("2026-06-30T16:00:00Z", "2026-06-30T16:00:00Z"),
        ("2025-12-31T23:30:00-04:00", "2026-01-01T03:30:00Z"),
        ("2024-03-01T00:15:00.5+00:30", "2024-02-29T23:45:00.5Z"),
        ("2000-01-01T00:00:00-00:00", "2000-01-01T00:00:00Z"),
    ] {
        assert_eq!(in_utc(given).unwrap().as_str(), expected, "{given}");
    }
    for refused in [
        "",
        "2026-06-30",
        "2026-06-30T16:00:00",
        "2026-02-30T16:00:00Z",
        "2026-06-30T16:00:00+24:00",
        "2026-06-30T16:00:00+02:60",
        "2026-06-30T16:00:00*02:00",
        "2026-06-30T16:00:00+0a:00",
        "0000-01-01T00:00:00+01:00",
        "é+02:00",
    ] {
        assert_eq!(in_utc(refused), None, "{refused}");
    }
}

#[test]
fn con_1_22_the_published_examples_are_read() {
    let session = read_session(SESSION.as_bytes()).unwrap();
    let reference_time = session.description.reference_time;
    assert_eq!(reference_time.as_str(), "2026-11-28T12:00:00.000000Z");
    let result = read_result(RESULT.as_bytes()).unwrap();
    assert_eq!(result.columns[1].name, "energy_kwh");
    assert!(result.columns[1].nullable);
    let precision = result.columns[1].form.precision.as_ref().unwrap();
    assert!(matches!(precision, PanelResultElementPrecision::Integer(it) if it.get() == 18));
    assert_eq!(result.rows.len(), 2);
    let capabilities = read_capabilities(CAPABILITIES.as_bytes()).unwrap();
    assert_eq!(capabilities.requests_at_once.get(), 8);
    let catalog = CatalogPages::first(CATALOG.as_bytes()).unwrap().whole();
    let names: Vec<&str> = catalog
        .items
        .iter()
        .map(|it| it.reference.as_str())
        .collect();
    assert_eq!(names, ["ZONES.NAME", "ENERGY"]);
}

#[test]
fn con_1_22_a_document_that_lacks_what_ceyx_needs_is_not_read() {
    let other = r#"{"contract":"accipiter.other"}"#;
    let major = r#"{"contract_version":"2.0.0"}"#;
    for more in [other, major, r#"{"ticket":1}"#, r#"{"kind":"next"}"#] {
        assert_eq!(read_session(with(SESSION, more).as_bytes()), None, "{more}");
    }
    for more in [
        major,
        r#"{"rows":[["North"]]}"#,
        r#"{"rows":[1]}"#,
        r#"{"columns":[{"name":"zone","type":"money","nullable":false}]}"#,
    ] {
        assert_eq!(read_result(with(RESULT, more).as_bytes()), None, "{more}");
    }
    for more in [r#"{"limits":{}}"#, r#"{"max_session_seconds":0}"#] {
        let body = with(CAPABILITIES, more);
        assert_eq!(read_capabilities(body.as_bytes()), None, "{more}");
    }
    assert_eq!(read_news(b"[]"), None);
    assert_eq!(read_news(br#"{"changed":[]}"#), None);
}

#[test]
fn con_1_27_every_value_of_a_result_keeps_its_form() {
    let columns = r#"[{"name":"a","type":"integer","bits":64,"signed":true,"nullable":true},
        {"name":"b","type":"float","bits":64,"nullable":true},
        {"name":"c","type":"timestamp","precision":"ms","with_time_zone":true,"nullable":true},
        {"name":"d","type":"list","element":{"type":"boolean"},"nullable":true},
        {"name":"e","type":"interval","nullable":true}]"#;
    let rows = r#"[[-3,1.5,null,[true,null],{"months":1}]]"#;
    let body = with(RESULT, &format!(r#"{{"columns":{columns},"rows":{rows}}}"#));
    let result = read_result(body.as_bytes()).unwrap();
    let number = |value| AccipiterValue::Number(AccipiterNumber::new(value).unwrap());
    let expected = [
        number(-3.0),
        number(1.5),
        AccipiterValue::Null,
        AccipiterValue::List(vec![AccipiterValue::Boolean(true), AccipiterValue::Null]),
        AccipiterValue::Object(vec![("months".to_owned(), number(1.0))]),
    ];
    assert_eq!(result.rows, [expected]);
    let unit = PanelResultElementPrecision::Text(PanelResultElementPrecisionText::Ms);
    assert_eq!(result.columns[2].form.precision, Some(unit));
    assert!(result.columns[3].form.element.is_some());
    assert_eq!(result.columns[0].form.signed, Some(true));
}

#[test]
fn con_10_7_the_unit_of_an_item_is_its_currency_or_its_measure() {
    let unit = |unit: &str| {
        let metric = format!(r#"{{"reference":"m","business":{{"unit":{unit}}}}}"#);
        let page = with(CATALOG, &format!(r#"{{"metrics":[{metric}]}}"#));
        let items = CatalogPages::first(page.as_bytes()).unwrap().whole().items;
        items
            .last()
            .and_then(|item: &CatalogItem| item.unit.clone())
    };
    assert_eq!(unit(r#"{"currency":"EUR"}"#).as_deref(), Some("EUR"));
    assert_eq!(unit(r#"{"ucum":"kW.h"}"#).as_deref(), Some("kW.h"));
    assert_eq!(unit(r#"{"other":"x"}"#), None);
}

/// The page of the catalog whose only metric is `metric`, with the cursor `cursor`.
fn page(metric: &str, cursor: Option<&str>) -> (u16, &'static str, String) {
    let cursor = cursor.map_or_else(String::new, |it| format!(r#","next_cursor":"{it}""#));
    let more = format!(r#"{{"datasets":[],"metrics":[{{"reference":"{metric}"}}]{cursor}}}"#);
    (200, "", with(CATALOG, &more))
}

/// The answer to a cursor of a catalog that is no longer the one in force.
fn cursor_invalid() -> (u16, &'static str, String) {
    let error = r#"{"contract":"accipiter.error","contract_version":"1.0.0","code":"ACC_DIS_CURSOR_INVALID","class":"invalid_request","message":"Any.","request_id":"r1"}"#;
    (400, "", error.to_owned())
}

#[tokio::test]
async fn dsg_9_4_the_catalog_is_asked_page_by_page_in_the_language_of_the_interface() {
    let answers = vec![
        page("one", Some("a/b=")),
        page("two", None),
        page("one", None),
    ];
    let mut accipiter = Scripted::start(answers).await;
    let (client, _) = client(&format!("{}/", accipiter.address));
    let spanish = client.catalog(&ana(), InterfaceLanguage::Spanish).await;
    let names: Vec<String> = spanish
        .outcome
        .unwrap()
        .items
        .into_iter()
        .map(|item| item.reference)
        .collect();
    assert_eq!(names, ["one", "two"]);
    let first = accipiter.request().await;
    assert!(first.starts_with("GET /v1/catalog?limit=500 HTTP/1.1\r\n"));
    assert!(first.contains("accept-language: es\r\n"));
    let second = accipiter.request().await;
    assert!(second.starts_with("GET /v1/catalog?limit=500&cursor=a%2Fb%3D HTTP/1.1\r\n"));
    let english = client.catalog(&ana(), InterfaceLanguage::English).await;
    assert!(english.outcome.is_ok());
    assert!(
        accipiter
            .request()
            .await
            .contains("accept-language: en\r\n")
    );
}

#[tokio::test]
async fn con_35_2_a_catalog_that_changes_between_two_pages_is_read_again_from_the_first() {
    let language = InterfaceLanguage::English;
    let answers = vec![page("old", Some("a")), cursor_invalid(), page("new", None)];
    let accipiter = Scripted::start(answers).await;
    let (first, _) = client(&accipiter.address);
    let catalog = first.catalog(&ana(), language).await.outcome.unwrap();
    assert_eq!(catalog.items[0].reference, "new");
    assert_eq!(catalog.items.len(), 1);
    let changing = [page("old", Some("a")), cursor_invalid()];
    let accipiter = Scripted::start(changing.iter().cloned().cycle().take(6).collect()).await;
    let (second, _) = client(&accipiter.address);
    let error = neighbor(second.catalog(&ana(), language).await);
    assert_eq!(error.upstream.code, "ACC_DIS_CURSOR_INVALID");
    // A page of another catalog without the error is no page of this one.
    let (status, headers, other) = page("other", None);
    let version = format!(r#"{{"catalog_version":"acc-cat1:{}"}}"#, "0".repeat(64));
    let other = (status, headers, with(&other, &version));
    let accipiter = Scripted::start(vec![page("old", Some("a")), other]).await;
    let (third, _) = client(&accipiter.address);
    assert_unavailable(&of_ceyx(third.catalog(&ana(), language).await));
}

#[tokio::test]
async fn dsg_9_4_pages_that_never_end_are_no_catalog() {
    let answers = vec![page("one", Some("a")); 1_000];
    let accipiter = Scripted::start(answers).await;
    let (client, _) = client(&accipiter.address);
    let called = client.catalog(&ana(), InterfaceLanguage::English).await;
    assert_unavailable(&of_ceyx(called));
}

#[test]
fn con_1_22_a_member_of_another_form_is_not_read() {
    let functions = with(CAPABILITIES, r#"{"functions":["query",1]}"#);
    let read = read_capabilities(functions.as_bytes()).unwrap();
    assert_eq!(read.functions.len(), 1);
    for more in [
        r#"{"limits":1}"#,
        r#"{"max_session_seconds":"1"}"#,
        r#"{"functions":{}}"#,
    ] {
        let body = with(CAPABILITIES, more);
        assert_eq!(read_capabilities(body.as_bytes()), None, "{more}");
    }
    let shortened = with(SESSION, r#"{"expiry_shortened":"no"}"#);
    assert_eq!(read_session(shortened.as_bytes()), None);
    let dataset = with(CATALOG, r#"{"datasets":[1]}"#);
    let catalog = CatalogPages::first(dataset.as_bytes()).unwrap().whole();
    assert_eq!(catalog.items.len(), 1);
}

#[test]
fn con_9_14_values_that_do_not_say_whether_there_are_more_are_no_answer() {
    let whole = RESULT.replace("\"receipt\"", "\"may_have_more\":true,\"receipt\"");
    assert!(read_values(whole.as_bytes()).unwrap().may_have_more);
    assert_eq!(read_values(RESULT.as_bytes()), None);
    for (from, to) in [
        ("\"may_have_more\":true", "\"may_have_more\":\"yes\""),
        ("accipiter.result", "accipiter.catalog"),
        ("\"columns\"", "\"others\""),
        ("\"rows\"", "\"others\""),
        ("\"request_id\"", "\"others\""),
    ] {
        assert_eq!(
            read_values(whole.replace(from, to).as_bytes()),
            None,
            "{to}"
        );
    }
}
