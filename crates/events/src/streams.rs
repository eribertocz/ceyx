//! The streams one server holds, by session (CON-14.1, CON-14.10, CON-14.12): opening one,
//! and what each learns when a step of its session is named.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard};

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, WallTime};
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_storage::sequence::{SequenceName, StepPlace};
use ceyx_storage::session::idle_end;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

use crate::changes::{Change, changes_after};
use crate::cursor::EventCursor;
use crate::lifetimes::{SessionLifetimes, SessionTimes, has_come};
use crate::log::{HeldSession, SessionAt, SessionLog};
use crate::news::{KnownNews, ToldNews, events_of};
use crate::read_only::mode_at_opening;
use crate::replay::first_events;
use crate::stream::{Stream, StreamNote, StreamSink};

/// The most streams of one session; a fifth is refused (CON-14.10).
pub const MOST_STREAMS: usize = 4;

/// The wait of `CYX_EVENT_TOO_MANY_STREAMS`, in seconds: the longest delay before a receiver
/// reconnects (CON-33.4), as proposed in issue 472.
pub const TOO_MANY_STREAMS_WAIT: u32 = 60;

/// The streams of one session.
pub(crate) struct SessionStreams {
    /// What the streams hold of the session.
    pub(crate) session: HeldSession,
    /// Each stream, by its number on this server.
    pub(crate) streams: BTreeMap<u64, HeldStream>,
}

/// A stream as the registry holds it.
pub(crate) struct HeldStream {
    /// What tells it.
    pub(crate) sender: UnboundedSender<StreamNote>,
    /// What it was told of each opening that is behind.
    pub(crate) told: ToldNews,
}

/// What the registry holds, behind its lock.
#[derive(Default)]
pub(crate) struct Held {
    /// The sessions with a stream, by the name of their sequence.
    pub(crate) sessions: BTreeMap<SequenceName, SessionStreams>,
    /// The sessions named by a step since they were last read.
    to_read: BTreeSet<SequenceName>,
    /// When each session was last used, as the server holds it in memory while it cannot write
    /// it (ADM-6.6), until the idle end it gives.
    kept_uses: BTreeMap<SequenceName, WallTime>,
    /// The steps of the library whose "done" a feed carried since they were last read.
    pub(crate) acts_to_read: Vec<StepPlace>,
    /// When each session last received an event of the library about each folder (CON-14.13).
    pub(crate) library_sent: BTreeMap<(SequenceName, String), MonotonicInstant>,
    /// The last news of Accipiter (CON-14.7).
    pub(crate) news: Option<KnownNews>,
    /// Whether the server is read-only (ADM-6.6), as its streams were last told (REL-6.4).
    pub(crate) is_read_only: bool,
    /// The number of the next stream.
    next_stream: u64,
    /// Whether the server is stopping: every stream ends (CON-33.4).
    closing: bool,
}

/// The event streams of one server (CON-14.1): one per Ceyx session and window, at most 4 per
/// session (CON-14.10). Each follows the steps of its session's sequence: a step that ends the
/// session sends `session_ended` on each of its streams and closes them; a step that holds
/// another role or other groups sends `capabilities_changed`; a step that changes only "last
/// used" or the tokens sends nothing (CON-14.12). A stream never writes a step, so it never moves
/// "last used" nor keeps a session alive (CON-33.5).
pub struct EventStreams {
    /// The clock port (ENG-4.2).
    clock: Arc<dyn Clock>,
    /// The times of SGN-2.10.
    lifetimes: SessionLifetimes,
    /// What the registry holds.
    held: Mutex<Held>,
}

impl Held {
    /// `times`, read from a step of `sequence`, with the use held in memory when it is later.
    fn with_kept_use(&self, sequence: &SequenceName, times: SessionTimes) -> SessionTimes {
        let kept = self.kept_uses.get(sequence).copied();
        SessionTimes {
            last_used: kept.map_or(times.last_used, |kept| kept.max(times.last_used)),
            ..times
        }
    }
}

impl EventStreams {
    /// No stream, on `clock`, for sessions of `lifetimes`.
    #[must_use]
    pub fn new(clock: Arc<dyn Clock>, lifetimes: SessionLifetimes) -> Self {
        Self {
            clock,
            lifetimes,
            held: Mutex::new(Held::default()),
        }
    }

    /// Opens a stream for the valid session of `sequence`, whose messages go to `sink`, for a
    /// receiver that gave `last_event_id` (CON-33.2; `None` without the header, an empty value
    /// when it cannot be read). The stream first sends `read_only_changed` with the mode of
    /// the server (REL-6.4), then what [`first_events`] gives, then
    /// `session_ending` when its warning is due (CON-14.8). It runs until the session ends or
    /// the answer closes.
    ///
    /// # Errors
    ///
    /// `CYX_EVENT_TOO_MANY_STREAMS` with a wait of 60 seconds when the session has 4 streams
    /// (CON-14.10); `CYX_SIGN_SESSION_ENDED` when the last step of the session ends it; the
    /// failure of storage; [`Failure::internal`] when the lock of the registry is broken.
    pub async fn open(
        self: &Arc<Self>,
        log: &dyn SessionLog,
        sequence: SequenceName,
        last_event_id: Option<&[u8]>,
        sink: Box<dyn StreamSink>,
    ) -> Result<(), Failure> {
        self.refuse_when_full(&sequence)?;
        let SessionAt::Live(mut current) = SessionAt::of(log.end(&sequence).await?) else {
            return Err(Failure::new(ErrorCode::SIGN_SESSION_ENDED));
        };
        current.times = self.lock()?.with_kept_use(&sequence, current.times);
        let mut first = first_events(log, &sequence, &current, last_event_id).await?;
        let (sender, inbox) = unbounded_channel();
        let (number, is_read_only) = self.register(&sequence, current.clone(), sender)?;
        first.insert(0, mode_at_opening(is_read_only, &current, last_event_id));
        let stream = Stream {
            sink,
            inbox,
            clock: Arc::clone(&self.clock),
            lifetimes: self.lifetimes,
            cursor: EventCursor::at(current.number),
            times: current.times,
            warned: None,
            versions: BTreeMap::new(),
        };
        let registry = Arc::clone(self);
        tokio::spawn(async move {
            stream.run(first).await;
            registry.remove(&sequence, number);
        });
        Ok(())
    }

    /// Notes that a step of the session of `sequence` was taken: a notice `session_step` named
    /// it (STO-5.11, STO-7.7), or this server wrote it and says so at once, without waiting for
    /// its feed (CON-14.12). A session without a stream here is not noted.
    pub fn note_step(&self, sequence: &SequenceName) {
        if let Ok(mut held) = self.lock()
            && held.sessions.contains_key(sequence)
        {
            held.to_read.insert(sequence.clone());
        }
    }

    /// Tells the streams of the session of `sequence`, now and when they open, that it was last
    /// used at `last_used`, which a server in read-only mode holds in memory: its idle end and
    /// its warning move as if a step recorded it (ADM-6.6, CON-14.8). Nothing is sent.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the registry is broken.
    pub fn used(&self, sequence: &SequenceName, last_used: WallTime) -> Result<(), Failure> {
        let (now, idle) = (self.clock.wall_time(), self.lifetimes.idle);
        let mut held = self.lock()?;
        held.kept_uses
            .retain(|_, kept| !has_come(now, idle_end(*kept, idle)));
        held.kept_uses.insert(sequence.clone(), last_used);
        if let Some(session) = held.sessions.get_mut(sequence) {
            session.session.times.last_used = last_used;
            let cursor = EventCursor::at(session.session.number);
            for stream in session.streams.values() {
                let _closed = stream
                    .sender
                    .send(StreamNote::Reached(cursor, session.session.times));
            }
        }
        Ok(())
    }

    /// Ends every stream with the comment `: closing`, and each one opened from now on after its
    /// first events: the server is stopping, and the receiver goes to another one (CON-33.4,
    /// ADM-8.6). A broken lock leaves them to the end of their connections.
    pub fn close(&self) {
        let Ok(mut held) = self.lock() else { return };
        held.closing = true;
        for session in held.sessions.values() {
            for stream in session.streams.values() {
                let _closed = stream.sender.send(StreamNote::Closing);
            }
        }
    }

    /// Reads again every session noted since the last call (CON-14.12), from the step its
    /// streams reached: a step that ends it sends `session_ended` on each stream and closes them;
    /// one that holds another role or other groups sends `capabilities_changed`; any other only
    /// moves the place and times the streams hold.
    ///
    /// # Errors
    ///
    /// The failure of storage: the session that failed, and those not yet read, are read at
    /// the next call. [`Failure::internal`] when the lock of the registry is broken.
    pub async fn read_noted(&self, log: &dyn SessionLog) -> Result<(), Failure> {
        let noted = std::mem::take(&mut self.lock()?.to_read);
        let mut remaining = noted.into_iter();
        while let Some(sequence) = remaining.next() {
            let Some(from) = self.held_session(&sequence)? else {
                continue;
            };
            match changes_after(log, &sequence, from).await {
                Ok(changes) => self.apply(&sequence, changes)?,
                Err(failure) => {
                    let mut held = self.lock()?;
                    held.to_read.insert(sequence);
                    held.to_read.extend(remaining);
                    return Err(failure);
                }
            }
        }
        Ok(())
    }

    /// The number of streams this server holds for the session of `sequence`.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the registry is broken.
    pub fn streams_of(&self, sequence: &SequenceName) -> Result<usize, Failure> {
        Ok(self
            .lock()?
            .sessions
            .get(sequence)
            .map_or(0, |session| session.streams.len()))
    }

    /// `CYX_EVENT_TOO_MANY_STREAMS` when the session of `sequence` has 4 streams.
    fn refuse_when_full(&self, sequence: &SequenceName) -> Result<(), Failure> {
        if self.streams_of(sequence)? < MOST_STREAMS {
            return Ok(());
        }
        Err(
            RetryAfterSeconds::new(TOO_MANY_STREAMS_WAIT).map_or_else(Failure::internal, |wait| {
                Failure::retry_after(RetryAfterErrorCode::EVENT_TOO_MANY_STREAMS, wait)
            }),
        )
    }

    /// Holds the stream that `sender` tells for the session of `sequence`, `current` as read,
    /// and gives its number and whether the server is read-only: a change of mode after that
    /// reaches `sender`.
    fn register(
        &self,
        sequence: &SequenceName,
        current: HeldSession,
        sender: UnboundedSender<StreamNote>,
    ) -> Result<(u64, bool), Failure> {
        self.refuse_when_full(sequence)?;
        let mut held = self.lock()?;
        let held = &mut *held;
        let number = held.next_stream;
        held.next_stream = number.wrapping_add(1);
        if held.closing {
            let _closed = sender.send(StreamNote::Closing);
        }
        let session = held
            .sessions
            .entry(sequence.clone())
            .or_insert_with(|| SessionStreams {
                session: current.clone(),
                streams: BTreeMap::new(),
            });
        if current.number > session.session.number {
            session.session = current;
        }
        // What is newer than an opening of the session is said again to each stream (CON-14.7).
        let mut told = ToldNews::new();
        let news = held.news.as_ref();
        for event in news.map_or_else(Vec::new, |news| {
            events_of(&session.session, news, &mut told)
        }) {
            let _closed = sender.send(StreamNote::Event(event));
        }
        session.streams.insert(number, HeldStream { sender, told });
        Ok((number, held.is_read_only))
    }

    /// What the streams of the session of `sequence` hold, or `None` when it has none.
    fn held_session(&self, sequence: &SequenceName) -> Result<Option<HeldSession>, Failure> {
        Ok(self
            .lock()?
            .sessions
            .get(sequence)
            .map(|session| session.session.clone()))
    }

    /// Tells each stream of the session of `sequence` what `changes` found.
    fn apply(&self, sequence: &SequenceName, changes: Vec<Change>) -> Result<(), Failure> {
        let mut held = self.lock()?;
        for mut change in changes {
            if let Change::Reached(reached) = &mut change {
                reached.times = held.with_kept_use(sequence, reached.times);
            }
            let Some(session) = held.sessions.get_mut(sequence) else {
                return Ok(());
            };
            let note = match change {
                Change::Ended(cursor) => {
                    for stream in session.streams.values() {
                        let _closed = stream.sender.send(StreamNote::Ended(cursor));
                    }
                    held.sessions.remove(sequence);
                    return Ok(());
                }
                Change::Event(event) => StreamNote::Event(event),
                Change::Reached(reached) => {
                    let note = StreamNote::Reached(EventCursor::at(reached.number), reached.times);
                    session.session = reached;
                    note
                }
            };
            for stream in session.streams.values() {
                let _closed = stream.sender.send(note.clone());
            }
        }
        Ok(())
    }

    /// Stops holding stream `number` of the session of `sequence`, which ended.
    fn remove(&self, sequence: &SequenceName, number: u64) {
        if let Ok(mut held) = self.lock()
            && let Some(session) = held.sessions.get_mut(sequence)
        {
            session.streams.remove(&number);
            if session.streams.is_empty() {
                held.sessions.remove(sequence);
            }
        }
    }

    /// The clock port.
    pub(crate) fn clock(&self) -> &dyn Clock {
        self.clock.as_ref()
    }

    /// What the registry holds, locked.
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, Held>, Failure> {
        self.held.lock().map_err(|_| Failure::internal())
    }
}
