//! The way of one server to the store (PRF-9.1): a proxy between them that is cut, made slow,
//! answers 5xx, or loses the answer of a "create" that took effect. The server and the store are
//! what they always are; only what passes between them breaks.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ceyx_clock_and_randomness::Clock;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::breakage::Kind;
use crate::dice::Dice;
use crate::http_message::Request;

/// The answer of a store that fails.
const FAILED: &[u8] =
    b"HTTP/1.1 503 Service Unavailable\r\ncontent-length: 0\r\nconnection: close\r\n\r\n";

/// How often a connection that hangs looks whether the way is whole again.
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// The way of a server to the store.
pub(crate) struct StoreWay {
    /// The server.
    server: usize,
    /// The store.
    store: SocketAddr,
    /// The clock that waits.
    clock: Arc<dyn Clock>,
    /// What happens to each request while something is broken.
    dice: Dice,
    /// What is broken now, of what this way knows.
    broken: Mutex<Vec<Kind>>,
}

/// What happens to one request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fate {
    /// It passes.
    Passes,
    /// Its connection closes at once.
    Closed,
    /// Nothing answers it until the way is whole again.
    Hangs,
    /// It is answered 503 and never reaches the store.
    Fails,
    /// It reaches the store and its answer is lost.
    Unheard,
}

impl StoreWay {
    /// The way of `server` to `store`, whole, drawing from `dice` and waiting on `clock`.
    pub(crate) const fn new(
        server: usize,
        store: SocketAddr,
        clock: Arc<dyn Clock>,
        dice: Dice,
    ) -> Self {
        Self {
            server,
            store,
            clock,
            dice,
            broken: Mutex::new(Vec::new()),
        }
    }

    /// Breaks `kind`, when it is of this way.
    pub(crate) fn break_down(&self, kind: Kind) {
        let is_reached = match kind {
            Kind::Cut(reach)
            | Kind::Slow(reach, _)
            | Kind::Errors(reach, _)
            | Kind::LostAnswers(reach, _) => reach.holds(self.server),
            Kind::Kill(_) | Kind::Clock(..) => false,
        };
        if is_reached {
            self.with_broken(|broken| broken.push(kind));
        }
    }

    /// Mends `kind`, once.
    pub(crate) fn mend(&self, kind: Kind) {
        self.with_broken(|broken| {
            if let Some(place) = broken.iter().position(|found| *found == kind) {
                broken.remove(place);
            }
        });
    }

    /// What `use_it` answers of what is broken.
    fn with_broken<Answer>(&self, use_it: impl FnOnce(&mut Vec<Kind>) -> Answer) -> Answer {
        use_it(&mut self.broken.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Whether the way is cut.
    fn is_cut(&self) -> bool {
        self.with_broken(|broken| broken.iter().any(|kind| matches!(kind, Kind::Cut(_))))
    }

    /// What happens to `request`, and how much later its answer comes.
    fn fate(&self, request: &Request) -> (Fate, Duration) {
        let mut fate = Fate::Passes;
        let mut late = Duration::ZERO;
        for kind in self.with_broken(|broken| broken.clone()) {
            let worse = match kind {
                Kind::Slow(_, by) => {
                    late += by;
                    continue;
                }
                Kind::Cut(_) if self.dice.happens(50) => Fate::Closed,
                Kind::Cut(_) => Fate::Hangs,
                Kind::Errors(_, percent) if self.dice.happens(percent) => Fate::Fails,
                Kind::LostAnswers(_, percent)
                    if request.is_create() && self.dice.happens(percent) =>
                {
                    Fate::Unheard
                }
                _ => continue,
            };
            // What never reaches the store is worse than an answer that is lost.
            if fate == Fate::Passes || fate == Fate::Unheard {
                fate = worse;
            }
        }
        (fate, late)
    }

    /// Passes every connection of `listener` on, each on its own task.
    pub(crate) async fn serve(self: Arc<Self>, listener: TcpListener) {
        loop {
            if let Ok((connection, _)) = listener.accept().await {
                let way = Arc::clone(&self);
                tokio::spawn(async move { way.pass(connection).await });
            }
        }
    }

    /// Passes the one request of `connection` on, and its answer back; `None` when either side
    /// closed before its end, which the other then sees.
    async fn pass(&self, mut connection: TcpStream) -> Option<()> {
        let request = Request::read(&mut connection).await?;
        let (fate, late) = self.fate(&request);
        match fate {
            Fate::Closed => return None,
            Fate::Hangs => {
                while self.is_cut() {
                    self.clock.sleep(LOOK_EVERY).await;
                }
                return None;
            }
            Fate::Fails => {
                self.clock.sleep(late).await;
                return connection.write_all(FAILED).await.ok();
            }
            Fate::Passes | Fate::Unheard => {}
        }
        let mut store = TcpStream::connect(self.store).await.ok()?;
        store.write_all(&request.closing()).await.ok()?;
        let mut answer = Vec::new();
        store.read_to_end(&mut answer).await.ok()?;
        self.clock.sleep(late).await;
        // A cut that came meanwhile loses the answer too.
        if fate == Fate::Unheard || self.is_cut() {
            return None;
        }
        connection.write_all(&answer).await.ok()
    }
}
