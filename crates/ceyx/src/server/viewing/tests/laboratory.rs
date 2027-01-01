//! The test implementation of Accipiter (PRF-2.12), a program each test starts and that ends with it.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;

use ceyx_accipiter_client::{Accipiter, AccipiterClient, RequestIdentifier};
use ceyx_clock_and_randomness::{Clock, SystemClock};
use ceyx_crypto::SystemRandomness;
use ceyx_http_client::{HttpClient, Method, OutboundCall, OutboundRequest};

/// The variable that holds the path of the program, which `just test` builds.
const PROGRAM: &str = "CEYX_LABORATORY";

/// A running laboratory.
pub(super) struct Laboratory {
    /// Its process, whose standard input ends it when it closes.
    process: Child,
    /// The address of Accipiter.
    address: String,
    /// The address of control.
    control: String,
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
        let address = |name: &str| {
            let (_, rest) = line.split_once(&format!("\"{name}\":\"")).unwrap();
            rest.split('"').next().unwrap().to_owned()
        };
        Self {
            address: address("address"),
            control: address("control"),
            process,
        }
    }

    /// What calls it.
    pub(super) fn client(&self) -> Arc<dyn Accipiter> {
        let clock: Arc<dyn Clock> = Arc::new(SystemClock);
        let http = HttpClient::new(Arc::clone(&clock)).unwrap();
        let randomness = Arc::new(SystemRandomness);
        Arc::new(AccipiterClient::new(&self.address, http, clock, randomness))
    }

    /// Asks the case `case`, a JSON document.
    pub(super) async fn case(&self, case: &str) {
        let request = OutboundRequest::new(Method::Put, &format!("{}/case", self.control), 1 << 20)
            .unwrap()
            .with_body(case.as_bytes().to_vec());
        let http = HttpClient::new(Arc::new(SystemClock)).unwrap();
        let answer = http.send(OutboundCall::Accipiter, request).await.unwrap();
        assert_eq!(answer.status(), 204);
    }

    /// The query in course, once there is exactly one.
    pub(super) async fn running(&self) -> RequestIdentifier {
        loop {
            let seen = self.seen().await;
            let (_, running) = seen.split_once("\"running\":{").unwrap();
            let (running, _) = running.split_once('}').unwrap();
            let queries: Vec<&str> = running.split(',').filter(|it| !it.is_empty()).collect();
            if let [query] = queries[..] {
                let identifier = query.split('"').nth(1).unwrap();
                return RequestIdentifier(identifier.to_owned());
            }
            tokio::task::yield_now().await;
        }
    }

    /// What it saw.
    pub(super) async fn seen(&self) -> String {
        let request = OutboundRequest::new(Method::Get, &format!("{}/seen", self.control), 1 << 20);
        let http = HttpClient::new(Arc::new(SystemClock)).unwrap();
        let answer = http.send(OutboundCall::Accipiter, request.unwrap()).await;
        String::from_utf8(answer.unwrap().into_body()).unwrap()
    }
}
