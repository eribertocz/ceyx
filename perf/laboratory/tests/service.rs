//! The laboratory as a neighbor: its limits, its errors, its sessions, its catalog, its keys,
//! when it does not answer, and what it saw (PRF-2.12).

#[cfg(test)]
mod support;

use std::sync::Arc;
use std::time::Duration;

use ceyx_perf_fixtures::Fixture;
use hyper::client::conn::http2;
use hyper::{Request, Response};
use hyper_util::rt::{TokioExecutor, TokioIo};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, RootCertStore};
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

use support::{Laboratory, TOKEN, ask, certificate, request, verified};

/// The first query of Dashboard A.
fn a_query() -> Value {
    Fixture::DashboardA.questions().swap_remove(0).query
}

#[tokio::test]
async fn prf_2_12_the_limits_are_the_defaults_of_accipiter_unless_the_case_says_others() {
    let laboratory = Laboratory::start(&[]);
    let capabilities = laboratory
        .ask("GET", "/v1/capabilities", &[], "")
        .await
        .unwrap()
        .json();
    assert_eq!(capabilities["contract"], "accipiter.capabilities");
    assert_eq!(capabilities["limits"]["requests_per_minute"], 120);
    assert_eq!(capabilities["limits"]["concurrent_requests"], 8);
    let case = json!({
        "limits": {"requests_per_minute": 2},
        "accipiter_version": "9.0.0",
        "members": {"capabilities": {"nobody_knows": true}},
    });
    laboratory.case(&case).await;
    let capabilities = laboratory
        .ask("GET", "/v1/capabilities", &[], "")
        .await
        .unwrap()
        .json();
    assert_eq!(capabilities["limits"]["requests_per_minute"], 2);
    assert_eq!(capabilities["accipiter_version"], "9.0.0");
    assert_eq!(capabilities["nobody_knows"], true);
    for status in [200, 200, 429] {
        let answer = laboratory.query(&a_query(), "json").await;
        assert_eq!(answer.status, status);
        if status == 429 {
            let problem = answer.json();
            assert_eq!(problem["code"], "ACC_LIM_RATE");
            assert!((1..=60).contains(&problem["retry_after_seconds"].as_u64().unwrap()));
        }
    }
}

#[tokio::test]
async fn prf_2_12_more_requests_at_once_than_the_limit_are_refused_and_counted() {
    let laboratory = Arc::new(Laboratory::start(&[]));
    let slow = json!({"failures": [{"operation": "query", "fault": {"slow": 400}}]});
    laboratory.case(&slow).await;
    let asking: Vec<_> = (0..9)
        .map(|_| {
            let laboratory = Arc::clone(&laboratory);
            tokio::spawn(async move { laboratory.query(&a_query(), "json").await })
        })
        .collect();
    let mut refused = 0;
    for asked in asking {
        let answer = asked.await.unwrap();
        if answer.status == 429 {
            assert_eq!(answer.json()["code"], "ACC_LIM_CONCURRENCY");
            refused += 1;
        }
    }
    assert_eq!(refused, 1);
    let seen = laboratory.seen().await;
    assert_eq!(seen["requests"]["query"]["anybody"], 9);
    assert_eq!(seen["most_at_once"]["anybody"], 8);
    assert_eq!(seen["over_limit"]["anybody"], 1);
}

#[tokio::test]
async fn prf_2_12_a_case_asks_for_any_error_by_its_code() {
    let laboratory = Laboratory::start(&[]);
    let known = json!({"code": "ACC_LIM_OVERLOADED", "retry_after_seconds": 7});
    let unknown = json!({"code": "ACC_NEW_THING", "class": "unavailable", "status": 503});
    for (refusal, status, seconds) in [(known, 503, 7), (unknown, 503, 30)] {
        let failure = json!({"operation": "query", "fault": {"refusal": refusal}});
        laboratory.case(&json!({"failures": [failure]})).await;
        let answer = laboratory.query(&a_query(), "json").await;
        assert_eq!(answer.status, status);
        let problem = answer.json();
        assert_eq!(problem["code"], refusal["code"]);
        assert_eq!(problem["retry_after_seconds"], seconds);
    }
    let batch = laboratory
        .ask("POST", "/v1/batch", &[], "{}")
        .await
        .unwrap();
    assert_eq!(batch.status, 501);
    assert_eq!(batch.json()["code"], "ACC_NOT_YET_AVAILABLE");
    assert_eq!(batch.json()["operation"], "createBatch");
}

#[tokio::test]
async fn prf_2_12_a_session_is_opened_told_the_news_renewed_and_closed() {
    let laboratory = Laboratory::start(&[]);
    let body = r#"{"reference_time":"2026-11-28T08:00:00-04:00"}"#;
    let session = laboratory.ask("POST", "/v1/sessions", &[], body).await;
    let session = session.unwrap().json();
    let ticket = session["ticket"].as_str().unwrap();
    let with = [("accipiter-session", ticket)];
    let mut asked: Value = serde_json::from_str(&request(&a_query(), "json")).unwrap();
    for (now, status) in [
        ("2026-11-28T08:00:00-04:00", 200),
        ("2026-11-28T12:00:00Z", 400),
    ] {
        asked["reference_time"] = json!(now);
        let answer = laboratory
            .ask("POST", "/v1/query", &with, &asked.to_string())
            .await
            .unwrap();
        assert_eq!(answer.status, status, "{now}");
        if status == 200 {
            let document = answer.json();
            let jws = document["receipt"].as_str().unwrap();
            let receipt = verified(jws, &laboratory.keys().await).unwrap();
            assert_eq!(receipt["session_id"], session["session_id"]);
            assert_eq!(receipt["reference_time"], now);
        }
    }
    let current = "/v1/sessions/current";
    let news = async || {
        let path = format!("{current}/news");
        laboratory
            .ask("GET", &path, &with, "")
            .await
            .unwrap()
            .json()
    };
    assert_eq!(news().await["changed"], json!([]));
    laboratory
        .case(&json!({"manifest_id": "m-2026-11-29-01"}))
        .await;
    assert_eq!(news().await["changed"], json!(["data"]));
    let renewed = laboratory
        .ask("POST", &format!("{current}/renew"), &with, "")
        .await
        .unwrap()
        .json();
    assert_eq!(renewed["changed"], json!(["data"]));
    assert_eq!(renewed["manifest_id"], "m-2026-11-29-01");
    for (method, status) in [("DELETE", 204), ("DELETE", 400), ("GET", 400)] {
        let answer = laboratory.ask(method, current, &with, "").await.unwrap();
        assert_eq!(answer.status, status, "{method}");
    }
}

#[tokio::test]
async fn prf_2_12_a_session_is_opened_on_a_publication_or_at_an_instant() {
    let laboratory = Laboratory::start(&[]);
    let open = async |body: Value| {
        let body = body.to_string();
        let answer = laboratory.ask("POST", "/v1/sessions", &[], &body);
        answer.await.unwrap().json()
    };
    let first = open(json!({"time_zone": "America/La_Paz"})).await;
    let of_first = json!({"manifest_id": first["manifest_id"]});
    assert_eq!(open(of_first.clone()).await["kind"], "current");
    let newer = json!({"manifest_id": "m-2026-11-29-01"});
    let refused = open(newer.clone()).await;
    assert_eq!(refused["code"], "ACC_SES_PUBLICATION_NOT_AVAILABLE");
    laboratory.case(&newer).await;
    assert_eq!(open(newer).await["kind"], "current");
    let past = open(of_first).await;
    assert_eq!(past["kind"], "past");
    assert_eq!(past["manifest_id"], first["manifest_id"]);
    let at = open(json!({"at": "2026-11-28T08:00:00Z"})).await;
    assert_eq!(at["kind"], "past");
    assert_eq!(at["reference_time"], "2026-11-28T08:00:00Z");
    let refused = open(json!({"time_zone": "UTC"})).await;
    assert_eq!(refused["code"], "ACC_SES_TIME_ZONE_NOT_ALLOWED");
}

#[tokio::test]
async fn prf_2_12_each_person_has_a_catalog_and_the_values_of_its_fields() {
    let laboratory = Laboratory::start(&[]);
    let whole = laboratory.ask("GET", "/v1/catalog", &[], "").await.unwrap();
    let tag = whole.headers["etag"].to_str().unwrap().to_owned();
    let with = [("if-none-match", tag.as_str())];
    let same = laboratory.ask("GET", "/v1/catalog", &with, "").await;
    assert_eq!(same.unwrap().status, 304);
    let mut elements = 0;
    let mut path = "/v1/catalog?limit=20&view=list".to_owned();
    loop {
        let page = laboratory.ask("GET", &path, &[], "").await.unwrap().json();
        for kind in ["datasets", "metrics"] {
            elements += page[kind].as_array().unwrap().len();
        }
        let Some(cursor) = page["next_cursor"].as_str() else {
            break;
        };
        path = format!("/v1/catalog?limit=20&view=list&cursor={cursor}");
    }
    assert_eq!(elements, 5 + 41);
    let hidden = ["stores.region", "amount_03"];
    laboratory
        .case(&json!({"people": {"anybody": {"hidden": hidden}}}))
        .await;
    let less = laboratory
        .ask("GET", "/v1/catalog", &with, "")
        .await
        .unwrap();
    let text = String::from_utf8(less.body).unwrap();
    assert!(hidden.iter().all(|name| !text.contains(name)));
    for (field, status) in [("stores.region", 404), ("sales.channel", 200)] {
        let body = json!({"field": field, "contains": "0", "limit": 3}).to_string();
        let answer = laboratory
            .ask("POST", "/v1/values", &[], &body)
            .await
            .unwrap();
        assert_eq!(answer.status, status, "{field}");
        if status == 200 {
            assert_eq!(answer.json()["rows"].as_array().unwrap().len(), 3);
            assert_eq!(answer.json()["may_have_more"], true);
        }
    }
}

#[tokio::test]
async fn prf_2_12_it_stops_answering_and_comes_back_at_the_same_address() {
    let laboratory = Laboratory::start(&[]);
    let ready = async || ask(laboratory.port, "GET", "/readyz", &[], "").await;
    assert_eq!(ready().await.unwrap().status, 200);
    laboratory.case(&json!({"not_ready": true})).await;
    assert_eq!(ready().await.unwrap().status, 503);
    laboratory.case(&json!({"stopped": true})).await;
    let address = ("127.0.0.1", laboratory.port);
    let mut refused = false;
    for _ in 0..100 {
        refused = TcpStream::connect(address).await.is_err();
        if refused {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(refused, "nothing listens while it is stopped");
    laboratory.case(&json!({})).await;
    for _ in 0..100 {
        if TcpStream::connect(address).await.is_ok() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(ready().await.unwrap().status, 200);
}

#[tokio::test]
async fn prf_2_12_it_says_what_it_saw_and_no_token() {
    let laboratory = Laboratory::start(&[]);
    let slow = json!({"operation": "query", "fault": {"slow": 5000}});
    let people = json!({"ana": {"token": TOKEN}});
    let case = json!({"people": people, "failures": [slow]});
    laboratory.case(&case).await;
    let query = a_query();
    let asked = laboratory.query(&query, "json");
    let left = tokio::time::timeout(Duration::from_millis(200), asked);
    assert!(left.await.is_err());
    let with = [("authorization", "Bearer another")];
    let answer = ask(laboratory.port, "GET", "/v1/capabilities", &with, "").await;
    assert_eq!(answer.unwrap().json()["code"], "ACC_IDN_TOKEN_INVALID");
    let mut seen = laboratory.seen().await;
    for _ in 0..100 {
        if seen["cancelled"]["query"] == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
        seen = laboratory.seen().await;
    }
    assert_eq!(seen["cancelled"], json!({"query": 1}));
    assert_eq!(seen["requests"]["query"], json!({"ana": 1}));
    assert_eq!(seen["unexpected_tokens"], 1);
    assert!(!seen.to_string().contains(TOKEN));
    assert_eq!(laboratory.control("DELETE", "/case", "").await.status, 204);
    assert_eq!(laboratory.seen().await["requests"], json!({}));
    let wrong = laboratory.control("PUT", "/case", r#"{"nothing":1}"#).await;
    assert_eq!(wrong.status, 400);
}

/// The answer of `/healthz` over TLS and HTTP/2, for a caller who trusts `authorities`.
#[cfg(test)]
async fn over_tls(port: u16, authorities: RootCertStore) -> Option<Response<()>> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let mut settings = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(authorities)
        .with_no_client_auth();
    settings.alpn_protocols = vec![b"h2".to_vec()];
    let stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let name = ServerName::try_from("localhost").unwrap();
    let connector = TlsConnector::from(Arc::new(settings));
    let stream = connector.connect(name, stream).await.ok()?;
    let io = TokioIo::new(stream);
    let (mut sender, connection) = http2::handshake(TokioExecutor::new(), io).await.unwrap();
    tokio::spawn(connection);
    let request = Request::get("https://localhost/healthz")
        .body(String::new())
        .unwrap();
    let answer = sender.send_request(request).await.unwrap();
    Some(answer.map(|_| ()))
}

#[tokio::test]
async fn prf_2_12_it_serves_https_with_the_certificate_it_is_given() {
    let (chain, key) = (
        certificate("localhost.pem"),
        certificate("localhost-key.pem"),
    );
    let laboratory = Laboratory::start(&["--certificate", &chain, "--key", &key]);
    let mut trusted = RootCertStore::empty();
    for authority in CertificateDer::pem_file_iter(certificate("authority.pem")).unwrap() {
        trusted.add(authority.unwrap()).unwrap();
    }
    let answer = over_tls(laboratory.port, trusted).await.unwrap();
    assert_eq!(answer.status(), 200);
    assert!(
        over_tls(laboratory.port, RootCertStore::empty())
            .await
            .is_none()
    );
}

#[tokio::test]
async fn prf_2_12_a_body_already_read_conflicts_with_a_session_as_the_first_time() {
    let laboratory = Laboratory::start(&[]);
    let opened = laboratory.ask("POST", "/v1/sessions", &[], "{}").await;
    let opened = opened.unwrap().json();
    let ticket = opened["ticket"].as_str().unwrap();
    let mut asked: Value = serde_json::from_str(&request(&a_query(), "json")).unwrap();
    for (time_zone, status) in [("UTC", 400), ("America/La_Paz", 200)] {
        asked["time_zone"] = json!(time_zone);
        let body = asked.to_string();
        // The same bytes without the session, and then with it.
        for (headers, expected) in [(vec![], 200), (vec![("accipiter-session", ticket)], status)] {
            let answer = laboratory.ask("POST", "/v1/query", &headers, &body).await;
            let answer = answer.unwrap();
            assert_eq!(answer.status, expected, "{time_zone}");
            if expected != 200 {
                assert_eq!(answer.json()["code"], "ACC_REC_SESSION_CONFLICT");
            }
        }
    }
}
