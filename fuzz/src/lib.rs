//! What the targets of the S3 store share: an invented S3-compatible neighbor that gives one
//! answer, the input of the target, to every request, and the store that calls it; and in
//! [`receipts`] what those of the receipt check share, and in [`filters`] what that of the filters of
//! the planner uses. Nothing here is shipped (TST-2.5 kind 15).

pub mod filters;
pub mod receipts;

use std::future::Future;
use std::sync::{Arc, OnceLock};

use ceyx_clock_and_randomness::{Clock, Randomness, ScriptedRandomness, SystemClock};
use ceyx_http_client::HttpClient;
use ceyx_storage::store::{Addressing, CredentialSource, S3Location, S3Store, StaticKeys};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::runtime::Runtime;

/// The most bytes of a request the neighbor reads.
const MOST_REQUEST_BYTES: usize = 1024 * 1024;

/// The random bytes each store is given: more than any call takes.
const RANDOM_BYTES: usize = 4096;

/// The one answer the neighbor gives.
pub struct Answer {
    /// The status.
    pub status: u16,
    /// The header lines, each a name and its value, before `content-length`.
    pub headers: Vec<(&'static str, Vec<u8>)>,
    /// The body.
    pub body: Vec<u8>,
}

impl Answer {
    /// The bytes of the answer, closing the connection after it.
    fn bytes(&self) -> Vec<u8> {
        let mut bytes = format!("HTTP/1.1 {} Answer\r\n", self.status).into_bytes();
        for (name, value) in &self.headers {
            bytes.extend_from_slice(name.as_bytes());
            bytes.extend_from_slice(b": ");
            bytes.extend_from_slice(value);
            bytes.extend_from_slice(b"\r\n");
        }
        bytes.extend_from_slice(
            format!(
                "content-length: {}\r\nconnection: close\r\n\r\n",
                self.body.len()
            )
            .as_bytes(),
        );
        bytes.extend_from_slice(&self.body);
        bytes
    }
}

/// What every run shares: one runtime and one client, made at the first run.
struct Shared {
    /// The runtime of the runs.
    runtime: Runtime,
    /// The client of the store, as the server makes it.
    http: Arc<HttpClient>,
}

/// The runtime and the client, made once; `None` when either cannot be made.
fn shared() -> Option<&'static Shared> {
    static SHARED: OnceLock<Option<Shared>> = OnceLock::new();
    SHARED
        .get_or_init(|| {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .ok()?;
            let clock: Arc<dyn Clock> = Arc::new(SystemClock);
            let http = Arc::new(HttpClient::new(clock).ok()?);
            Some(Shared { runtime, http })
        })
        .as_ref()
}

/// Runs `call` with the endpoint of a neighbor that gives `answer` to every request, and the
/// client of the store; nothing when the neighbor cannot listen.
pub fn with_neighbor<F, Call>(answer: &Answer, call: Call)
where
    Call: FnOnce(String, Arc<HttpClient>) -> F,
    F: Future,
{
    let Some(shared) = shared() else {
        return;
    };
    shared.runtime.block_on(async {
        let Ok(listener) = TcpListener::bind("127.0.0.1:0").await else {
            return;
        };
        let Ok(address) = listener.local_addr() else {
            return;
        };
        let bytes = answer.bytes();
        let serving = tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(serve(stream, bytes.clone()));
            }
        });
        call(format!("http://{address}"), Arc::clone(&shared.http)).await;
        serving.abort();
    });
}

/// Reads one request on `stream`, its head and the body its `content-length` gives, and writes
/// `answer`.
async fn serve(mut stream: TcpStream, answer: Vec<u8>) {
    let mut request = Vec::new();
    let mut buffer = [0; 8192];
    loop {
        if let Some(head_end) = head_end(&request)
            && request.len() >= head_end + body_length(request.get(..head_end).unwrap_or_default())
        {
            break;
        }
        match stream.read(&mut buffer).await {
            Ok(0) | Err(_) => return,
            Ok(read) => request.extend_from_slice(buffer.get(..read).unwrap_or_default()),
        }
        if request.len() > MOST_REQUEST_BYTES {
            return;
        }
    }
    let _ = stream.write_all(&answer).await;
    let _ = stream.shutdown().await;
}

/// The end of the head of `request`, after its empty line, once it is read.
fn head_end(request: &[u8]) -> Option<usize> {
    request
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|position| position + 4)
}

/// The length of the body the head `head` announces; 0 without `content-length`.
fn body_length(head: &[u8]) -> usize {
    String::from_utf8_lossy(head)
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.trim().eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.trim().parse().ok())
        .unwrap_or(0)
}

/// The store of the bucket `ceyx`, path style, at `endpoint`, with the credentials of
/// `source`; `None` when its location cannot be made.
#[must_use]
pub fn store(endpoint: &str, source: CredentialSource, http: Arc<HttpClient>) -> Option<S3Store> {
    let location = S3Location::new(endpoint, "ceyx", "site", "us-east-1", Addressing::Path).ok()?;
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let randomness: Arc<dyn Randomness> = Arc::new(ScriptedRandomness::new(vec![0; RANDOM_BYTES]));
    Some(S3Store::new(location, source, http, clock, randomness))
}

/// Invented static keys.
#[must_use]
pub fn static_keys() -> Option<CredentialSource> {
    StaticKeys::from_environment(&|variable| match variable {
        "AWS_ACCESS_KEY_ID" => Some("AKIDEXAMPLE".to_owned()),
        "AWS_SECRET_ACCESS_KEY" => Some("secret".to_owned()),
        _ => None,
    })
    .ok()
    .map(CredentialSource::StaticKeys)
}
