//! One message of HTTP/1.1, read whole from a connection: what the way to the store passes on
//! (`store_way.rs`). It is read by hand, for `hyper` stays behind its doors (ENG-1.2), and only
//! as far as the requests of the storage client need: a head, then a body of its
//! `content-length`.

use tokio::io::{AsyncRead, AsyncReadExt};

/// The end of the head.
const HEAD_END: &[u8] = b"\r\n\r\n";

/// The most bytes of a message: past the largest object Ceyx writes, and its head.
const MOST_BYTES: usize = 64 * 1_024 * 1_024;

/// A request of the storage client.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Request {
    /// The head, up to its last line.
    head: String,
    /// The body.
    body: Vec<u8>,
}

impl Request {
    /// Reads one request, or answers `None` when the connection ends before it does.
    pub(crate) async fn read(from: &mut (impl AsyncRead + Unpin)) -> Option<Self> {
        let mut received = Vec::new();
        let end = loop {
            if let Some(end) = position(&received, HEAD_END) {
                break end;
            }
            more(from, &mut received).await?;
        };
        let head = std::str::from_utf8(received.get(..end)?).ok()?.to_owned();
        let start = end + HEAD_END.len();
        let length = content_length(&head)?;
        while received.len() < start + length {
            more(from, &mut received).await?;
        }
        let body = received.get(start..start + length)?.to_vec();
        Some(Self { head, body })
    }

    /// Whether it creates an object.
    pub(crate) fn is_create(&self) -> bool {
        self.head.starts_with("PUT ")
    }

    /// Its bytes, asking the store to close the connection after its answer, so that the end of
    /// the answer is the end of the connection. No signature covers `connection`.
    pub(crate) fn closing(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.head.len() + self.body.len() + 64);
        for line in self.head.split("\r\n") {
            if name_of(line) != "connection" {
                bytes.extend_from_slice(line.as_bytes());
                bytes.extend_from_slice(b"\r\n");
            }
        }
        bytes.extend_from_slice(b"connection: close\r\n\r\n");
        bytes.extend_from_slice(&self.body);
        bytes
    }
}

/// Reads what comes next into `received`; `None` at the end, or past the most bytes.
async fn more(from: &mut (impl AsyncRead + Unpin), received: &mut Vec<u8>) -> Option<()> {
    let read = from.read_buf(received).await.ok()?;
    (read > 0 && received.len() <= MOST_BYTES).then_some(())
}

/// Where `part` starts in `bytes`.
fn position(bytes: &[u8], part: &[u8]) -> Option<usize> {
    bytes.windows(part.len()).position(|window| window == part)
}

/// The name of the header `line`, in lowercase.
fn name_of(line: &str) -> String {
    line.split(':').next().unwrap_or_default().to_lowercase()
}

/// The length of the body of `head`: 0 without one, `None` when it is no number.
fn content_length(head: &str) -> Option<usize> {
    head.split("\r\n")
        .find(|line| name_of(line) == "content-length")
        .map_or(Some(0), |line| line.split_once(':')?.1.trim().parse().ok())
}
