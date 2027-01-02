//! One open stream (CON-33): its first events, what the registry tells it, the comment every 20
//! seconds, `session_ending` when its warning is due, and its end.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Period, every};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::{EventEvent, Identity};
use ceyx_http_server::{Delivery, EventSender};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::cursor::EventCursor;
use crate::library::{JOINED_WITHIN, PublishedVersion};
use crate::lifetimes::{
    SessionEnd, SessionLifetimes, SessionTimes, ending_detail, has_come, until,
};
use crate::message::{CLOSING, Event, KEEP_ALIVE};

/// The time between two comment lines (CON-33.3).
pub const KEEP_ALIVE_PERIOD: Duration = Duration::from_secs(20);

/// The future of a message sent to a stream.
pub type SinkFuture<'a> = Pin<Box<dyn Future<Output = Delivery> + Send + 'a>>;

/// Where the messages of a stream go: the [`EventSender`] of its answer (CON-33.6).
pub trait StreamSink: Send + Sync {
    /// Sends `message`; [`Delivery::Closed`] once the answer has ended.
    fn send(&self, message: Vec<u8>) -> SinkFuture<'_>;
}

impl StreamSink for EventSender {
    fn send(&self, message: Vec<u8>) -> SinkFuture<'_> {
        Box::pin(Self::send(self, message))
    }
}

/// What the registry tells a stream.
#[derive(Clone, Debug)]
pub(crate) enum StreamNote {
    /// An event to send.
    Event(Event),
    /// A version was published: send `version_published` with the last one of the second that starts
    /// with it (CON-14.14).
    Published(PublishedVersion, EventCursor),
    /// The server became read-only, or writes again: send `read_only_changed` (REL-6.4).
    ReadOnly(bool),
    /// The session reached a step without an event: its new place and times.
    Reached(EventCursor, SessionTimes),
    /// The session ended: send `session_ended` and close (SGN-4.3, CON-14.12).
    Ended(EventCursor),
    /// The server is stopping: send the comment `: closing` and close (CON-33.4).
    Closing,
}

/// What a stream holds while it is open.
pub(crate) struct Stream {
    /// Where its messages go.
    pub(crate) sink: Box<dyn StreamSink>,
    /// What the registry tells it.
    pub(crate) inbox: UnboundedReceiver<StreamNote>,
    /// The clock port (ENG-4.2).
    pub(crate) clock: Arc<dyn Clock>,
    /// The times of SGN-2.10.
    pub(crate) lifetimes: SessionLifetimes,
    /// The step of the session reached.
    pub(crate) cursor: EventCursor,
    /// The times of the session, as last read.
    pub(crate) times: SessionTimes,
    /// The end the stream already warned of.
    pub(crate) warned: Option<SessionEnd>,
    /// The version to tell of each dashboard, and since when it is to be told.
    pub(crate) versions: BTreeMap<Identifier, (Identity, MonotonicInstant)>,
}

/// What a turn of the stream decided.
enum Turn {
    /// Go on.
    Open,
    /// The stream ends: the session ended, or the answer closed.
    Closed,
}

impl Stream {
    /// Runs the stream: sends `first`, then, until it closes, what the registry tells it, a
    /// comment every 20 seconds (CON-33.3), `session_ending` when the warning of the end that
    /// comes first is due, again at each connection (CON-14.8), and `session_ended` when the
    /// session ends by time (SGN-4.3). It ends when the session ends or the answer closes.
    pub(crate) async fn run(mut self, first: Vec<Event>) {
        for event in first {
            if matches!(self.send(&event).await, Turn::Closed) {
                return;
            }
        }
        let clock = Arc::clone(&self.clock);
        let Some(period) = Period::new(KEEP_ALIVE_PERIOD) else {
            return;
        };
        let mut keep_alive = every(clock.as_ref(), period);
        loop {
            let turn = if let Some(turn) = self.due().await {
                turn
            } else {
                let wake = self.next_instant();
                tokio::select! {
                    biased;
                    note = self.inbox.recv() => self.take(note).await,
                    () = keep_alive.tick() => self.write(KEEP_ALIVE.to_vec()).await,
                    () = clock.sleep(wake) => Turn::Open,
                }
            };
            if matches!(turn, Turn::Closed) {
                return;
            }
        }
    }

    /// Sends what is due now: `session_ended` once the end has come, `session_ending` once its
    /// warning is due and not yet sent; `None` when nothing is due.
    async fn due(&mut self) -> Option<Turn> {
        let now = self.clock.wall_time();
        let end = self.lifetimes.first_end(self.times);
        if has_come(now, end.at) {
            let ended = Event::plain(EventEvent::SessionEnded, self.cursor);
            self.send(&ended).await;
            return Some(Turn::Closed);
        }
        if self.warned != Some(end) && has_come(now, self.lifetimes.warning(end)) {
            self.warned = Some(end);
            let ending = Event {
                detail: ending_detail(end, now),
                ..Event::plain(EventEvent::SessionEnding, self.cursor)
            };
            return Some(self.send(&ending).await);
        }
        self.version_due().await
    }

    /// Sends `version_published` of a dashboard whose second passed; `None` when there is none.
    async fn version_due(&mut self) -> Option<Turn> {
        let mut versions = self.versions.iter();
        let due = versions.find(|(_, (_, since))| self.joins_for(*since).is_zero());
        let due = due?.0.clone();
        let (version, _) = self.versions.remove(&due)?;
        let published = Event::version_published(due, version, self.cursor);
        Some(self.send(&published).await)
    }

    /// How long the versions of a dashboard published after `since` still join the one to tell.
    fn joins_for(&self, since: MonotonicInstant) -> Duration {
        let passed = self.clock.monotonic().duration_since(since);
        JOINED_WITHIN.saturating_sub(passed.unwrap_or_default())
    }

    /// The time until the next warning, end or version to tell.
    fn next_instant(&self) -> Duration {
        let end = self.lifetimes.first_end(self.times);
        let instant = if self.warned == Some(end) {
            end.at
        } else {
            self.lifetimes.warning(end)
        };
        let until = until(self.clock.wall_time(), instant);
        let versions = self.versions.values();
        let version = versions.map(|(_, since)| self.joins_for(*since));
        version.min().map_or(until, |version| version.min(until))
    }

    /// Takes in `note`, what the registry told; a registry that dropped the stream closes it.
    async fn take(&mut self, note: Option<StreamNote>) -> Turn {
        match note {
            Some(StreamNote::Event(event)) => {
                self.cursor = event.cursor;
                self.send(&event).await
            }
            Some(StreamNote::Published(published, cursor)) => {
                self.cursor = cursor;
                let since = self.clock.monotonic();
                let version = published.version;
                self.versions
                    .entry(published.dashboard)
                    .and_modify(|(last, _)| last.clone_from(&version))
                    .or_insert((version, since));
                Turn::Open
            }
            Some(StreamNote::ReadOnly(read_only)) => {
                self.send(&Event::read_only_changed(read_only, self.cursor))
                    .await
            }
            Some(StreamNote::Reached(cursor, times)) => {
                self.cursor = cursor;
                self.times = times;
                Turn::Open
            }
            Some(StreamNote::Ended(cursor)) => {
                self.send(&Event::plain(EventEvent::SessionEnded, cursor))
                    .await;
                Turn::Closed
            }
            Some(StreamNote::Closing) => {
                self.write(CLOSING.to_vec()).await;
                Turn::Closed
            }
            None => Turn::Closed,
        }
    }

    /// Sends `event`, made at the time of the clock.
    async fn send(&self, event: &Event) -> Turn {
        match event.message(self.clock.wall_time()) {
            Ok(message) => self.write(message).await,
            Err(_) => Turn::Closed,
        }
    }

    /// Writes `message` to the stream.
    async fn write(&self, message: Vec<u8>) -> Turn {
        match self.sink.send(message).await {
            Delivery::Queued => Turn::Open,
            Delivery::Closed => Turn::Closed,
        }
    }
}
