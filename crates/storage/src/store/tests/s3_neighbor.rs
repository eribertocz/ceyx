//! The store's neighbor for the S3 tests: a local server that takes connections one after
//! another, reads one HTTP/1.1 request on each, records it and writes the next scripted answer
//! with `connection: close`. It writes HTTP by hand: `hyper` stays behind its door.

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{
    Clock, ManualClock, MonotonicInstant, Randomness, ScriptedRandomness, Sleep, WallTime,
};
use ceyx_http_client::HttpClient;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::store::{Addressing, CredentialSource, ObjectStore, S3Location, S3Store, StaticKeys};

/// 2026-12-10T09:00:00Z, in nanoseconds.
pub(super) const START: i128 = 1_796_893_200_000_000_000;

/// What the neighbor does with one request.
#[derive(Clone)]
pub(super) enum Script {
    /// Answers this status, these headers and this body.
    Answer(u16, Vec<(&'static str, &'static str)>, Vec<u8>),
    /// Answers 200 with the body of the first `PUT` it read.
    EchoFirstPut,
    /// Closes the connection without answering.
    Close,
    /// Never answers and keeps the connection open.
    Silence,
}

/// The answer of `status` with no header and an empty body.
pub(super) fn status(code: u16) -> Script {
    Script::Answer(code, Vec::new(), Vec::new())
}

/// The answer 200 with `body`.
pub(super) fn found(body: &[u8]) -> Script {
    Script::Answer(200, Vec::new(), body.to_vec())
}

/// A request the neighbor read.
#[derive(Clone, Debug)]
pub(super) struct Recorded {
    /// The method.
    pub(super) method: String,
    /// The path, before `?`.
    pub(super) path: String,
    /// The query, after `?`; empty without one.
    pub(super) query: String,
    /// Each header, its name in lowercase.
    pub(super) headers: Vec<(String, String)>,
    /// The body.
    pub(super) body: Vec<u8>,
}

impl Recorded {
    /// The value of the header `name`.
    pub(super) fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(found, _)| found == name)
            .map(|(_, value)| value.as_str())
    }
}

/// A running neighbor.
pub(super) struct Neighbor {
    /// The port it listens on.
    pub(super) port: u16,
    /// Each request, once read.
    requests: UnboundedReceiver<Recorded>,
}

impl Neighbor {
    /// Starts a neighbor that answers the requests with `scripts`, in order; once they are
    /// spent, it closes each connection.
    pub(super) async fn start(scripts: Vec<Script>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let (sender, requests) = unbounded_channel();
        tokio::spawn(serve(listener, scripts, sender));
        Self { port, requests }
    }

    /// `http://127.0.0.1:<port>`.
    pub(super) fn endpoint(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Waits for the next request read.
    pub(super) async fn next_request(&mut self) -> Recorded {
        self.requests.recv().await.unwrap()
    }

    /// The requests read and not taken yet.
    pub(super) fn received(&mut self) -> Vec<Recorded> {
        let mut found = Vec::new();
        while let Ok(request) = self.requests.try_recv() {
            found.push(request);
        }
        found
    }
}

/// Takes connections one after another and answers each with the next script.
async fn serve(listener: TcpListener, scripts: Vec<Script>, sender: UnboundedSender<Recorded>) {
    let mut scripts = scripts.into_iter();
    let mut first_put: Option<Vec<u8>> = None;
    while let Ok((mut stream, _)) = listener.accept().await {
        let Some(request) = read_request(&mut stream).await else {
            continue;
        };
        if request.method == "PUT" && first_put.is_none() {
            first_put = Some(request.body.clone());
        }
        let _ = sender.send(request);
        match scripts.next().unwrap_or(Script::Close) {
            Script::Answer(code, headers, body) => answer(&mut stream, code, &headers, &body).await,
            Script::EchoFirstPut => {
                let body = first_put.clone().unwrap_or_default();
                answer(&mut stream, 200, &[], &body).await;
            }
            Script::Close => {}
            Script::Silence => std::future::pending::<()>().await,
        }
    }
}

/// Writes an answer and closes the connection.
async fn answer(stream: &mut TcpStream, code: u16, headers: &[(&str, &str)], body: &[u8]) {
    let mut head = format!(
        "HTTP/1.1 {code} Answer\r\ncontent-length: {}\r\nconnection: close\r\n",
        body.len()
    );
    for (name, value) in headers {
        head.push_str(name);
        head.push_str(": ");
        head.push_str(value);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes()).await;
    let _ = stream.write_all(body).await;
    let _ = stream.shutdown().await;
}

/// Reads one request: its head and the body of its `content-length`.
async fn read_request(stream: &mut TcpStream) -> Option<Recorded> {
    let mut received = Vec::new();
    let mut buffer = [0_u8; 4096];
    loop {
        if let Some(end) = received.windows(4).position(|window| window == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&received[..end]).into_owned();
            let recorded = parse_head(&head);
            let length = recorded
                .header("content-length")
                .map_or(0, |value| value.parse::<usize>().unwrap());
            if received.len() >= end + 4 + length {
                let body = received[end + 4..end + 4 + length].to_vec();
                return Some(Recorded { body, ..recorded });
            }
        }
        let read = stream.read(&mut buffer).await.ok()?;
        if read == 0 {
            return None;
        }
        received.extend_from_slice(&buffer[..read]);
    }
}

/// The method, the target and the headers of a request head.
fn parse_head(head: &str) -> Recorded {
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap().split(' ');
    let method = first.next().unwrap().to_owned();
    let target = first.next().unwrap();
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.to_lowercase(), value.trim().to_owned()))
        .collect();
    Recorded {
        method,
        path: path.to_owned(),
        query: query.to_owned(),
        headers,
        body: Vec::new(),
    }
}

/// A clock that tells the test each sleep asked of it, then waits on a manual clock.
pub(super) struct TellingClock {
    /// The clock it waits on.
    manual: ManualClock,
    /// Where it tells each sleep.
    sleeps: UnboundedSender<Duration>,
}

impl Clock for TellingClock {
    fn wall_time(&self) -> WallTime {
        self.manual.wall_time()
    }

    fn monotonic(&self) -> MonotonicInstant {
        self.manual.monotonic()
    }

    fn sleep(&self, duration: Duration) -> Sleep {
        let sleep = self.manual.sleep(duration);
        let _ = self.sleeps.send(duration);
        sleep
    }
}

/// A store under test, with what moves it.
pub(super) struct Rig {
    /// The store.
    pub(super) store: Arc<S3Store>,
    /// The manual clock of the store and of its client.
    pub(super) clock: ManualClock,
    /// Each pause the store asked of its clock.
    pub(super) sleeps: UnboundedReceiver<Duration>,
}

/// Keys without a session token.
pub(super) fn keys() -> StaticKeys {
    keys_with(None)
}

/// Keys with the session token `token`, when given.
pub(super) fn keys_with(token: Option<&'static str>) -> StaticKeys {
    StaticKeys::from_environment(&|variable| match variable {
        "AWS_ACCESS_KEY_ID" => Some("AKIDEXAMPLE".to_owned()),
        "AWS_SECRET_ACCESS_KEY" => Some("secret".to_owned()),
        "AWS_SESSION_TOKEN" => token.map(str::to_owned),
        _ => None,
    })
    .unwrap()
}

/// A store on `neighbor`, path style, bucket `ceyx`, prefix `site`, whose randomness gives
/// `random`, whose clock starts at `start` (nanoseconds since 1970).
pub(super) fn rig(neighbor: &Neighbor, keys: StaticKeys, random: Vec<u8>, start: i128) -> Rig {
    rig_with_source(neighbor, CredentialSource::StaticKeys(keys), random, start)
}

/// A store on `neighbor` as [`rig`] makes it, with the credentials of `source`.
pub(super) fn rig_with_source(
    neighbor: &Neighbor,
    source: CredentialSource,
    random: Vec<u8>,
    start: i128,
) -> Rig {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(start));
    let (sender, sleeps) = unbounded_channel();
    let telling: Arc<dyn Clock> = Arc::new(TellingClock {
        manual: clock.clone(),
        sleeps: sender,
    });
    let http = Arc::new(HttpClient::new(Arc::new(clock.clone())).unwrap());
    let location = S3Location::new(
        &neighbor.endpoint(),
        "ceyx",
        "site",
        "us-east-1",
        Addressing::Path,
    )
    .unwrap();
    let randomness: Arc<dyn Randomness> = Arc::new(ScriptedRandomness::new(random));
    let store = S3Store::new(location, source, http, telling, randomness);
    Rig {
        store: Arc::new(store),
        clock,
        sleeps,
    }
}

/// A store on `neighbor` with plain keys, two zero random bytes per retry, at [`START`].
pub(super) fn plain_rig(neighbor: &Neighbor) -> Rig {
    rig(neighbor, keys(), vec![0; 64], START)
}

/// Lets the other tasks run a few times.
pub(super) async fn yield_a_few_times() {
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
}

/// Scripts of `count` answers 200 with one byte.
pub(super) fn found_times(count: usize) -> Vec<Script> {
    vec![found(&[1]); count]
}

/// The store's pauses are told before they start: waits for the next one.
pub(super) async fn next_pause(rig: &mut Rig) -> Duration {
    rig.sleeps.recv().await.unwrap()
}

/// Runs `count` reads that each succeed, to fill the budget of retries.
pub(super) async fn warm(rig: &Rig, count: usize) {
    let object = super::name("w");
    for _ in 0..count {
        rig.store.read(&object, 16).await.unwrap();
    }
}
