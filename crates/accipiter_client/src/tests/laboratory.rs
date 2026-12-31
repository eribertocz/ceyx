//! The test implementation of Accipiter (PRF-2.12), a program each test starts and that ends with
//! it. Its control address is asked through the door of the HTTP calls, on the real clock.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;

use ceyx_clock_and_randomness::SystemClock;
use ceyx_contracts::document::Node;
use ceyx_http_client::{HttpClient, Method, OutboundCall, OutboundRequest};

use crate::document::{field, integer, object, text};

/// The variable that holds the path of the program, which `just test` builds.
const PROGRAM: &str = "CEYX_LABORATORY";

/// A running laboratory.
pub(super) struct Laboratory {
    /// Its process, whose standard input ends it when it closes.
    process: Child,
    /// The address of Accipiter.
    pub(super) address: String,
    /// The address of control.
    control: String,
    /// What asks the address of control.
    http: HttpClient,
}

impl Drop for Laboratory {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

impl Laboratory {
    /// Starts it on the fixtures of Dashboard A, with `arguments` besides.
    pub(super) fn start(arguments: &[String]) -> Self {
        let program = std::env::var_os(PROGRAM)
            .expect("CEYX_LABORATORY names the program `just laboratory` builds");
        let mut process = Command::new(program)
            .args(["--with-parent", "--fixtures", "dashboard_a"])
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the laboratory starts");
        let mut line = String::new();
        BufReader::new(process.stdout.take().expect("its output"))
            .read_line(&mut line)
            .expect("its addresses");
        let addresses = object(line.as_bytes()).expect("a line of JSON");
        let address = |name: &str| text(&addresses, name).expect("an address").to_owned();
        Self {
            address: address("address"),
            control: address("control"),
            process,
            http: HttpClient::new(Arc::new(SystemClock)).expect("a client"),
        }
    }

    /// Asks the control address, and gives the status and the body of its answer.
    async fn control(&self, method: Method, path: &str, body: &str) -> (u16, Vec<u8>) {
        let request = OutboundRequest::new(method, &format!("{}{path}", self.control), 1 << 20)
            .expect("a request")
            .with_body(body.as_bytes().to_vec());
        let answer = self.http.send(OutboundCall::Accipiter, request).await;
        let answer = answer.expect("the control answers");
        (answer.status(), answer.into_body())
    }

    /// Asks the case `case`, a JSON document.
    pub(super) async fn case(&self, case: &str) {
        let (status, body) = self.control(Method::Put, "/case", case).await;
        assert_eq!(status, 204, "{}", String::from_utf8_lossy(&body));
    }

    /// Asks that each request of `operation` ends with `fault`, a JSON value.
    pub(super) async fn fails(&self, operation: &str, fault: &str) {
        let failure = format!(r#"{{"operation":"{operation}","fault":{fault}}}"#);
        self.case(&format!(r#"{{"failures":[{failure}]}}"#)).await;
    }

    /// Asks that each request of `operation` is refused with `code`, waiting `seconds`.
    pub(super) async fn refuses(&self, operation: &str, code: &str, seconds: u32) {
        let refusal = format!(r#"{{"code":"{code}","retry_after_seconds":{seconds}}}"#);
        self.fails(operation, &format!(r#"{{"refusal":{refusal}}}"#))
            .await;
    }

    /// What it saw.
    pub(super) async fn seen(&self) -> Node {
        let (_, body) = self.control(Method::Get, "/seen", "").await;
        object(&body).expect("what it saw")
    }

    /// How many requests of `operation` it saw, of everybody.
    pub(super) async fn requests(&self, operation: &str) -> i64 {
        let seen = self.seen().await;
        let people = field(&seen, "requests").and_then(|requests| field(requests, operation));
        match people {
            Some(Node::Object(people)) => people
                .iter()
                .map(|(_, count)| match count {
                    Node::Integer(count) => count.get(),
                    _ => 0,
                })
                .sum(),
            _ => 0,
        }
    }

    /// The identifier of the one query in course, once there is one.
    pub(super) async fn running(&self) -> String {
        loop {
            let seen = self.seen().await;
            if let Some(Node::Object(running)) = field(&seen, "running")
                && let Some((identifier, _)) = running.first()
            {
                return identifier.clone();
            }
        }
    }

    /// Waits until the caller left `count` queries and none is in course.
    pub(super) async fn left(&self, count: i64) {
        loop {
            let seen = self.seen().await;
            let cancelled =
                field(&seen, "cancelled").and_then(|cancelled| integer(cancelled, "query"));
            let is_idle = field(&seen, "running") == Some(&Node::Object(Vec::new()));
            if cancelled == Some(count) && is_idle {
                return;
            }
        }
    }
}
