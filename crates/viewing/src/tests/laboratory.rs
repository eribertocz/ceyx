//! The test implementation of Accipiter (PRF-2.12), a program each test starts and that ends with it.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;

use ceyx_clock_and_randomness::SystemClock;
use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_open_json_object,
};
use ceyx_http_client::{HttpClient, Method, OutboundCall, OutboundRequest};

use crate::view::node::{integer, member, members, text};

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
    /// Starts it on the fixtures of Dashboard A.
    pub(super) fn start() -> Self {
        let program = std::env::var_os(PROGRAM)
            .expect("CEYX_LABORATORY names the program `just laboratory` builds");
        let mut process = Command::new(program)
            .args(["--with-parent", "--fixtures", "dashboard_a"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the laboratory starts");
        let mut line = String::new();
        BufReader::new(process.stdout.take().expect("its output"))
            .read_line(&mut line)
            .expect("its addresses");
        let addresses = read(&line);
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

    /// Asks a case where these things go wrong, each `(operation, times, fault)` or, with a question,
    /// `(operation:question, times, fault)`; 0 times is every one.
    pub(super) async fn fails(&self, failures: &[(&str, u32, &str)]) {
        let written = failures.iter().map(|(operation, times, fault)| {
            let (operation, question) = operation.split_once(':').unwrap_or((operation, ""));
            let question = match question {
                "" => String::new(),
                name => format!(r#""question":"{name}","#),
            };
            let times = match times {
                0 => String::new(),
                times => format!(r#""times":{times},"#),
            };
            format!(r#"{{"operation":"{operation}",{question}{times}"fault":{fault}}}"#)
        });
        let written: Vec<String> = written.collect();
        self.case(&format!(r#"{{"failures":[{}]}}"#, written.join(",")))
            .await;
    }

    /// What it saw.
    async fn seen(&self) -> Node {
        let (_, body) = self.control(Method::Get, "/seen", "").await;
        read(&String::from_utf8(body).unwrap())
    }

    /// The sum of the counts of everybody in the member `name` of what it saw, of `operation`.
    pub(super) async fn count(&self, name: &str, operation: &str) -> i64 {
        let seen = self.seen().await;
        let found = member(&seen, name).and_then(|counts| member(counts, operation));
        match found {
            Some(Node::Integer(count)) => count.get(),
            Some(people) => members(people)
                .iter()
                .filter_map(|(person, _)| integer(people, person))
                .sum(),
            None => 0,
        }
    }

    /// How many queries are in course.
    pub(super) async fn running(&self) -> usize {
        member(&self.seen().await, "running").map_or(0, |running| members(running).len())
    }

    /// Waits until `count` queries are in course.
    pub(super) async fn runs(&self, count: usize) {
        while self.running().await != count {
            tokio::task::yield_now().await;
        }
    }

    /// The most requests of a person at once.
    pub(super) async fn most_at_once(&self) -> i64 {
        let seen = self.seen().await;
        let most = member(&seen, "most_at_once").expect("the most at once");
        let people = members(most).iter();
        people
            .filter_map(|(person, _)| integer(most, person))
            .max()
            .unwrap_or_default()
    }
}

/// The object `text` holds.
pub(super) fn read(text: &str) -> Node {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(16 << 20).unwrap(),
        depth: MaxDepth::new(64).unwrap(),
    };
    read_open_json_object(text.as_bytes(), limits).expect("an object")
}
