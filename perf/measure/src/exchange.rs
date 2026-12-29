//! The laboratory as a program of its own, and a connection to it that costs almost nothing: the
//! time of the caller counts in what is measured, so it writes and reads bytes and no more.

use std::error::Error;
use std::io;
use std::net::Ipv4Addr;
use std::process::Stdio;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::{Child, Command};

/// The variable with the path of the program.
const PROGRAM: &str = "CEYX_LABORATORY";

/// Limits that no run reaches.
const NO_LIMITS: &str =
    r#"{"limits":{"requests_per_minute":1000000000,"concurrent_requests":1000000}}"#;

/// A running laboratory, which ends with this program.
pub(crate) struct Laboratory {
    /// Its port.
    pub(crate) port: u16,
    /// Its process, stopped when this is dropped.
    _process: Child,
}

impl Laboratory {
    /// Starts the program that `CEYX_LABORATORY` names, with both dashboards and no limits.
    pub(crate) async fn start() -> Result<Self, Box<dyn Error>> {
        let program = std::env::var_os(PROGRAM).ok_or("CEYX_LABORATORY is not set")?;
        let mut process = Command::new(program)
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;
        let output = process
            .stdout
            .take()
            .ok_or("the laboratory has no output")?;
        let mut line = String::new();
        BufReader::new(output).read_line(&mut line).await?;
        let addresses: Value = serde_json::from_str(&line)?;
        let port = |name: &str| -> Option<u16> {
            addresses[name].as_str()?.rsplit(':').next()?.parse().ok()
        };
        let control = port("control").ok_or("the laboratory said no address")?;
        let mut connection = Line::open(control).await?;
        connection.send("PUT", "/case", NO_LIMITS).await?;
        Ok(Self {
            port: port("address").ok_or("the laboratory said no address")?,
            _process: process,
        })
    }
}

/// The request to Accipiter that asks `query`, for a document of JSON.
pub(crate) fn question(query: &Value) -> String {
    json!({
        "contract": "accipiter.request",
        "contract_version": "1.0.0",
        "query": query,
        "result_format": "json",
    })
    .to_string()
}

/// A connection in HTTP/1.1 that stays open.
pub(crate) struct Line {
    /// The connection.
    stream: TcpStream,
    /// The bytes read of an answer.
    read: Vec<u8>,
}

impl Line {
    /// Opens a connection to `port` of this machine.
    pub(crate) async fn open(port: u16) -> io::Result<Self> {
        let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await?;
        stream.set_nodelay(true)?;
        Ok(Self {
            stream,
            read: Vec::with_capacity(64 * 1_024),
        })
    }

    /// The time from the first byte of `question` to the last one of its answer.
    pub(crate) async fn ask(&mut self, question: &str) -> io::Result<Duration> {
        self.send("POST", "/v1/query", question).await
    }

    /// Sends `body` as `method` to `path` and reads the whole answer, which must be a success.
    async fn send(&mut self, method: &str, path: &str, body: &str) -> io::Result<Duration> {
        let request = format!(
            "{method} {path} HTTP/1.1\r\nhost: localhost\r\nauthorization: Bearer measure\r\n\
             content-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
            body.len()
        );
        self.read.clear();
        let start = Instant::now();
        self.stream.write_all(request.as_bytes()).await?;
        while !is_whole(&self.read)? {
            if self.stream.read_buf(&mut self.read).await? == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
        }
        Ok(start.elapsed())
    }
}

/// Whether `read` holds a whole answer, by the length its head states.
fn is_whole(read: &[u8]) -> io::Result<bool> {
    let Some(end) = read.windows(4).position(|bytes| bytes == b"\r\n\r\n") else {
        return Ok(false);
    };
    let head = String::from_utf8_lossy(&read[..end]);
    if !head.starts_with("HTTP/1.1 2") {
        let status = head.lines().next().unwrap_or_default();
        return Err(io::Error::other(format!(
            "the laboratory answered {status}"
        )));
    }
    let length = head
        .lines()
        .find_map(|line| line.strip_prefix("content-length: "))
        .and_then(|text| text.parse().ok())
        .unwrap_or(0);
    Ok(read.len() - end - 4 >= length)
}
