//! A laboratory started as a test of any crate starts it, a caller, and what a caller checks of
//! an answer: written from Accipiter's published contracts, with nothing of the laboratory.
#![allow(
    dead_code,
    reason = "each file of tests is a program of its own and uses a part"
)]

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

use arrow::ipc::reader::StreamReader;
use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};
use hyper::body::{Body, Bytes, Frame, SizeHint};
use hyper::client::conn::http1;
use hyper::{HeaderMap, Request, StatusCode};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use std::convert::Infallible;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};
use tokio::net::TcpStream;

/// A running laboratory, which ends with the test.
pub struct Laboratory {
    /// Its process.
    process: Child,
    /// The port of Accipiter.
    pub port: u16,
    /// The port of control.
    control: u16,
}

impl Drop for Laboratory {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// An answer.
#[derive(Debug)]
pub struct Answer {
    /// Its status.
    pub status: StatusCode,
    /// Its headers.
    pub headers: HeaderMap,
    /// Its bytes until its end, or until it was cut.
    pub body: Vec<u8>,
    /// Whether it had its end.
    pub is_whole: bool,
    /// How long after the question its first bytes came.
    pub first: Duration,
}

impl Answer {
    /// Its document.
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }
}

/// The body of a request, sent at once.
pub struct Sent(Option<Bytes>);

impl Body for Sent {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        Poll::Ready(self.0.take().map(|bytes| Ok(Frame::data(bytes))))
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::with_exact(self.0.as_ref().map_or(0, |bytes| bytes.len() as u64))
    }
}

/// The access token of the tests.
pub const TOKEN: &str = "a-token-of-the-tests";

impl Laboratory {
    /// Starts it with `arguments`.
    pub fn start(arguments: &[&str]) -> Self {
        let mut process = Command::new(env!("CARGO_BIN_EXE_laboratory"))
            .args(arguments)
            .arg("--with-parent")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(process.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let addresses: Value = serde_json::from_str(&line).unwrap();
        let port = |name: &str| {
            let address = addresses[name].as_str().unwrap();
            address.rsplit(':').next().unwrap().parse().unwrap()
        };
        Self {
            port: port("address"),
            control: port("control"),
            process,
        }
    }

    /// Asks the case `case`.
    pub async fn case(&self, case: &Value) {
        let answer = ask(self.control, "PUT", "/case", &[], &case.to_string())
            .await
            .unwrap();
        assert_eq!(
            answer.status,
            204,
            "{}",
            String::from_utf8_lossy(&answer.body)
        );
    }

    /// Asks the control address.
    pub async fn control(&self, method: &str, path: &str, body: &str) -> Answer {
        ask(self.control, method, path, &[], body).await.unwrap()
    }

    /// Why it refuses the case `case`.
    pub async fn refused(&self, case: &Value) -> String {
        let answer = self.control("PUT", "/case", &case.to_string()).await;
        assert_eq!(answer.status, 400, "{case}");
        answer.json()["error"].as_str().unwrap().to_owned()
    }

    /// The identifier of the one query in course, once there is one.
    pub async fn running(&self) -> String {
        for _ in 0..200 {
            let seen = self.seen().await;
            if let Some((id, _)) = seen["running"].as_object().unwrap().iter().next() {
                return id.clone();
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("no query is in course")
    }

    /// What it saw.
    pub async fn seen(&self) -> Value {
        self.control("GET", "/seen", "").await.json()
    }

    /// Asks Accipiter as the person of [`TOKEN`], with `headers` besides.
    pub async fn ask(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Result<Answer, hyper::Error> {
        let token = format!("Bearer {TOKEN}");
        let mut every = vec![("authorization", token.as_str())];
        every.extend(headers);
        ask(self.port, method, path, &every, body).await
    }

    /// Asks `query` in `format`.
    pub async fn query(&self, query: &Value, format: &str) -> Answer {
        self.ask("POST", "/v1/query", &[], &request(query, format))
            .await
            .unwrap()
    }

    /// The published keys.
    pub async fn keys(&self) -> Value {
        ask(
            self.port,
            "GET",
            "/.well-known/accipiter-receipt-keys",
            &[],
            "",
        )
        .await
        .unwrap()
        .json()
    }
}

/// The request to Accipiter that asks `query` in `format`.
pub fn request(query: &Value, format: &str) -> String {
    json!({
        "contract": "accipiter.request",
        "contract_version": "1.0.0",
        "query": query,
        "result_format": format,
    })
    .to_string()
}

/// Asks `port` of this machine, and reads the answer until its end or until it is cut.
pub async fn ask(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> Result<Answer, hyper::Error> {
    let stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let (mut sender, connection) = http1::handshake(TokioIo::new(stream)).await?;
    tokio::spawn(connection);
    let mut request = Request::builder().method(method).uri(path);
    request = request.header("host", "localhost");
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let bytes = (!body.is_empty()).then(|| Bytes::from(body.to_owned()));
    let start = Instant::now();
    let response = sender
        .send_request(request.body(Sent(bytes)).unwrap())
        .await?;
    let (head, mut body) = response.into_parts();
    let mut read = Vec::new();
    let mut first = None;
    let mut is_whole = true;
    while let Some(frame) =
        std::future::poll_fn(|context| Pin::new(&mut body).poll_frame(context)).await
    {
        let Ok(frame) = frame else {
            is_whole = false;
            break;
        };
        first.get_or_insert_with(|| start.elapsed());
        read.extend(frame.into_data().unwrap());
    }
    Ok(Answer {
        status: head.status,
        headers: head.headers,
        body: read,
        is_whole,
        first: first.unwrap_or_default(),
    })
}

/// The bytes that `text` writes in base64url without padding.
fn from_base64url(text: &str) -> Vec<u8> {
    let digits = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let values = text.chars().map(|digit| digits.find(digit).unwrap());
    let bits: Vec<bool> = values
        .flat_map(|value| (0..6).rev().map(move |place| value >> place & 1 == 1))
        .collect();
    let (bytes, _) = bits.as_chunks::<8>();
    bytes
        .iter()
        .map(|bits| bits.iter().fold(0, |byte, bit| byte << 1 | u8::from(*bit)))
        .collect()
}

/// The bytes that `jws` signs, before anyone reads them.
pub fn payload_of(jws: &str) -> Vec<u8> {
    from_base64url(jws.split('.').nth(1).unwrap())
}

/// The receipt that `jws` signs, when the key of `keys` it names signed it.
pub fn verified(jws: &str, keys: &Value) -> Option<Value> {
    let parts: Vec<&str> = jws.split('.').collect();
    let header: Value = serde_json::from_slice(&from_base64url(parts[0])).unwrap();
    assert_eq!(header["alg"], "EdDSA");
    let key = keys["keys"]
        .as_array()
        .unwrap()
        .iter()
        .find(|key| key["kid"] == header["kid"])?;
    let public = from_base64url(key["x"].as_str().unwrap());
    let message = format!("{}.{}", parts[0], parts[1]);
    UnparsedPublicKey::new(&ED25519, public)
        .verify(message.as_bytes(), &from_base64url(parts[2]))
        .ok()?;
    serde_json::from_slice(&from_base64url(parts[1])).ok()
}

/// The rows of a whole Arrow stream; nothing when it is cut.
pub fn rows_of(stream: &[u8]) -> Option<usize> {
    // Without its end mark a stream is invalid, although its reader may stop in silence.
    let has_end = stream.ends_with(&[0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0]);
    let mut rows = 0;
    for batch in StreamReader::try_new(stream, None).ok()? {
        rows += batch.ok()?.num_rows();
    }
    has_end.then_some(rows)
}

/// The text of the file `name` of the certificates that the chaos of the server uses.
pub fn certificate(name: &str) -> String {
    let folder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/ceyx/examples/chaos/installation/invented/"
    );
    format!("{folder}{name}")
}
