//! An Accipiter whose answers a test writes, for what the laboratory does not answer.

use ceyx_contracts::document::{Node, canonical_bytes};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use crate::document::{object, without};

/// A running one.
pub(super) struct Scripted {
    /// Its address.
    pub(super) address: String,
    /// Each request it read, as text.
    requests: UnboundedReceiver<String>,
}

impl Scripted {
    /// Starts one that gives `answers`, each a status, more headers and a body, one to each request
    /// in their order, each on a connection of its own.
    pub(super) async fn start(answers: Vec<(u16, &'static str, String)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let (sender, requests) = unbounded_channel();
        tokio::spawn(async move {
            for (status, headers, body) in answers {
                let (mut stream, _) = listener.accept().await.unwrap();
                sender.send(read_request(&mut stream).await).unwrap();
                let head = format!(
                    "HTTP/1.1 {status} Any\r\nconnection: close\r\n{headers}content-length: {}\r\n\r\n",
                    body.len()
                );
                // A client that has enough of an answer leaves before its end.
                let _ = stream.write_all(head.as_bytes()).await;
                let _ = stream.write_all(body.as_bytes()).await;
            }
        });
        Self { address, requests }
    }

    /// The next request it read.
    pub(super) async fn request(&mut self) -> String {
        self.requests.recv().await.unwrap()
    }
}

/// Reads one request: its head and the body its `content-length` gives.
async fn read_request(stream: &mut TcpStream) -> String {
    let mut received = Vec::new();
    loop {
        let text = String::from_utf8_lossy(&received).into_owned();
        if let Some((head, body)) = text.split_once("\r\n\r\n") {
            let length = head
                .lines()
                .find_map(|line| line.strip_prefix("content-length: "))
                .map_or(0, |length| length.parse().unwrap());
            if body.len() >= length {
                return text;
            }
        }
        let read = stream.read_buf(&mut received).await.unwrap();
        assert!(read > 0, "the request was cut");
    }
}

/// The document `body` with the members `more`, an object, in place of its own.
pub(super) fn with(body: &str, more: &str) -> String {
    let document = object(body.as_bytes()).unwrap();
    let Some(Node::Object(more)) = object(more.as_bytes()) else {
        panic!("an object");
    };
    let names: Vec<&str> = more.iter().map(|(name, _)| name.as_str()).collect();
    let Node::Object(mut members) = without(&document, &names) else {
        panic!("an object");
    };
    members.extend(more);
    String::from_utf8(canonical_bytes(&Node::Object(members))).unwrap()
}
