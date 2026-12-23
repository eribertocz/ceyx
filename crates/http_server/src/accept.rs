//! The limits on connections (CON-29.13): a connection whose TLS handshake has not ended 10
//! seconds after it was accepted is closed; at most 4 096 connections are open at once, and
//! while that many are, the next waits in the queue of the system; after a failed accept the
//! server waits 100 milliseconds before it accepts again. None of these writes an answer.

use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use ceyx_clock_and_randomness::Sleep;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{OwnedSemaphorePermit, watch};

/// How long after it was accepted a connection may take to end its TLS handshake.
pub(crate) const HANDSHAKE_LIMIT: Duration = Duration::from_secs(10);

/// The most connections open at once.
pub(crate) const OPEN_CONNECTIONS: usize = 4_096;

/// How long the server waits after a failed accept before it accepts again.
pub(crate) const ACCEPT_PAUSE: Duration = Duration::from_millis(100);

/// What the server accepts connections from: a listening socket, or a scripted one in tests.
pub(crate) trait Listener: Send + Sync {
    /// The next connection of the queue of the system, and the address of its peer.
    fn next(&self) -> impl Future<Output = io::Result<(TcpStream, SocketAddr)>> + Send;
}

impl Listener for TcpListener {
    fn next(&self) -> impl Future<Output = io::Result<(TcpStream, SocketAddr)>> + Send {
        self.accept()
    }
}

/// A connection just accepted, with what limits it.
pub(crate) struct OpenConnection {
    /// The connection.
    pub(crate) stream: TcpStream,
    /// The address of its peer.
    pub(crate) peer: SocketAddr,
    /// Ends when its TLS handshake must have ended ([`HANDSHAKE_LIMIT`]), counted from the
    /// accept.
    pub(crate) handshake_deadline: Sleep,
    /// Its place among the open connections ([`OPEN_CONNECTIONS`]), given back when it closes.
    pub(crate) place: OwnedSemaphorePermit,
    /// Says when the connections close (ADM-8.6).
    pub(crate) closing: watch::Receiver<bool>,
}
