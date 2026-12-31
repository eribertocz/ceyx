//! The frames of one call, in the order the browser reads them (CON-32.3).

use std::collections::BTreeMap;

use super::answer::{
    ResultHead, ResultTail, end_payload, has_whole_rows, head_payload, is_answer, tail_payload,
};
use super::frame::{AskPosition, Frame, FrameKind, MOST_PAYLOAD_BYTES};
use crate::document::canonical_bytes;
use crate::generated::{PanelResultDocument, write_panel_result};

/// The most asks whose rows travel at once (CON-32.3, PRF-3.15).
pub const MOST_OPEN_STREAMS: usize = 4;

/// The most asks of a call (CON-9.16).
pub const MOST_ASKS: u32 = 120;

/// The most bytes of a whole JSON payload, in however many frames it goes: 16 MiB (CON-10.18).
pub const MOST_JSON_BYTES: usize = 16 * MOST_PAYLOAD_BYTES;

/// A frame that cannot be written: a defect of the caller, and nothing of the call changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameRefusal {
    /// The call has no ask at this position.
    UnknownAsk,
    /// The frame does not follow the ones before it: the ask has its answer or has no `head`,
    /// it was cancelled, or the call ended.
    OutOfOrder,
    /// [`MOST_OPEN_STREAMS`] asks are open already.
    TooManyStreams,
    /// The payload is over [`MOST_JSON_BYTES`].
    TooLong,
    /// The answer has a row without one cell for each of its columns, or a calculated column without
    /// one value for each row; or the tail has no receipt or more than 11, or its state is `partial`
    /// with no failed query or more than 11 (CON-10.15).
    NotAnAnswer,
}

/// How far an ask is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Progress {
    /// Its `head` was written, and not its `tail`.
    Open,
    /// It has its answer.
    Answered,
    /// It was cancelled before its whole answer.
    Cancelled,
}

/// Writes the frames of one call.
#[derive(Debug)]
pub struct CallFrames {
    /// The number of asks of the call.
    asks: u32,
    /// The asks that have a frame, or were cancelled.
    progress: BTreeMap<AskPosition, Progress>,
    /// Whether `end` was written.
    ended: bool,
}

impl CallFrames {
    /// The frames of a call of `asks` asks, none written; `None` over [`MOST_ASKS`].
    ///
    /// ```
    /// use ceyx_contracts::frames::CallFrames;
    ///
    /// let mut call = CallFrames::new(0).unwrap();
    /// assert!(call.end().is_ok());
    /// assert!(call.beat().is_err());
    /// assert!(CallFrames::new(121).is_none());
    /// ```
    #[must_use]
    pub const fn new(asks: u32) -> Option<Self> {
        if asks > MOST_ASKS {
            return None;
        }
        Some(Self {
            asks,
            progress: BTreeMap::new(),
            ended: false,
        })
    }

    /// The whole answer `document` of `ask`: one frame, or as many as CON-10.18 says.
    ///
    /// ```
    /// use ceyx_contracts::frames::{AskPosition, CallFrames, FrameKind};
    /// use ceyx_contracts::generated::*;
    ///
    /// let zero = ceyx_contracts::document::SafeInteger::new(0).unwrap();
    /// let document = PanelResultDocument {
    ///     ask: "a1".to_owned(),
    ///     calculated: None,
    ///     columns: None,
    ///     confidence: None,
    ///     contract: PanelResultContract::CeyxPanelResult,
    ///     contract_version: "1.0.0".to_owned(),
    ///     data_as_of: None,
    ///     error: None,
    ///     fallback: None,
    ///     filter: None,
    ///     members: None,
    ///     more: None,
    ///     not_current: None,
    ///     notices: None,
    ///     panel: ceyx_contracts::document::Identifier::parse("sales"),
    ///     part: PanelResultPart::Values,
    ///     partial: None,
    ///     parts: None,
    ///     receipts: None,
    ///     rows: None,
    ///     sequence: zero,
    ///     state: PanelResultState::WaitingForFilter,
    ///     then: None,
    ///     timing: PanelResultTiming { ceyx_ms: zero, waited_ms: zero },
    ///     waiting_for: ceyx_contracts::document::Identifier::parse("region").map(|id| vec![id]),
    /// };
    /// let mut call = CallFrames::new(1).unwrap();
    /// let frames = call.result(AskPosition(0), &document).unwrap();
    /// assert_eq!(frames[0].kind(), FrameKind::Result);
    /// assert!(call.result(AskPosition(0), &document).is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// [`FrameRefusal`]: the ask is unknown or has a frame, a row of the document or of one of its
    /// parts lacks a cell or has one more, or the document is over [`MOST_JSON_BYTES`].
    pub fn result(
        &mut self,
        ask: AskPosition,
        document: &PanelResultDocument,
    ) -> Result<Vec<Frame>, FrameRefusal> {
        self.expect(ask, None)?;
        if !has_whole_rows(document) {
            return Err(FrameRefusal::NotAnAnswer);
        }
        let payload = canonical_bytes(&write_panel_result(document));
        let frames = json_frames(FrameKind::Result, ask, payload)?;
        self.progress.insert(ask, Progress::Answered);
        Ok(frames)
    }

    /// Opens the stream of `ask` with `head`.
    ///
    /// ```
    /// use ceyx_contracts::document::{Identifier, SafeInteger};
    /// use ceyx_contracts::frames::{AskPosition, CallFrames, ResultHead, StreamPart};
    ///
    /// let head = ResultHead {
    ///     ask: "a1".to_owned(),
    ///     panel: Identifier::parse("sales").unwrap(),
    ///     part: StreamPart::Values,
    ///     sequence: SafeInteger::new(1).unwrap(),
    ///     columns: Vec::new(),
    /// };
    /// let mut call = CallFrames::new(1).unwrap();
    /// assert!(call.head(AskPosition(0), &head).is_ok());
    /// assert!(call.head(AskPosition(1), &head).is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// [`FrameRefusal`]: the ask is unknown or has a frame, four are open, or the head is over
    /// [`MOST_JSON_BYTES`].
    pub fn head(
        &mut self,
        ask: AskPosition,
        head: &ResultHead,
    ) -> Result<Vec<Frame>, FrameRefusal> {
        self.expect(ask, None)?;
        if self.count(Progress::Open) >= MOST_OPEN_STREAMS {
            return Err(FrameRefusal::TooManyStreams);
        }
        let frames = json_frames(FrameKind::Head, ask, head_payload(head))?;
        self.progress.insert(ask, Progress::Open);
        Ok(frames)
    }

    /// The next `bytes` of the stream of `ask`, exactly as Accipiter sent them: one frame, which
    /// takes them without a copy, or as many as 1 MiB asks for; none for no byte.
    ///
    /// ```
    /// use ceyx_contracts::frames::{AskPosition, CallFrames, FrameRefusal};
    ///
    /// let refused = CallFrames::new(1).unwrap().rows(AskPosition(0), vec![1, 2]);
    /// assert_eq!(refused, Err(FrameRefusal::OutOfOrder));
    /// ```
    ///
    /// # Errors
    ///
    /// [`FrameRefusal`]: the ask is unknown, or its stream is not open.
    pub fn rows(&self, ask: AskPosition, bytes: Vec<u8>) -> Result<Vec<Frame>, FrameRefusal> {
        self.expect(ask, Some(Progress::Open))?;
        if bytes.is_empty() {
            return Ok(Vec::new());
        }
        if bytes.len() <= MOST_PAYLOAD_BYTES {
            return frame_of(FrameKind::Rows, ask, bytes).map(|frame| vec![frame]);
        }
        bytes
            .chunks(MOST_PAYLOAD_BYTES)
            .map(|part| frame_of(FrameKind::Rows, ask, part.to_vec()))
            .collect()
    }

    /// Ends the stream of `ask` with `tail`, which holds the verdict.
    ///
    /// ```
    /// use ceyx_contracts::document::SafeInteger;
    /// use ceyx_contracts::frames::{AskPosition, CallFrames, FrameRefusal, ResultTail};
    /// use ceyx_contracts::generated::*;
    ///
    /// let zero = SafeInteger::new(0).unwrap();
    /// let error = ErrorDocument {
    ///     accepted: None,
    ///     available_in: None,
    ///     class: ErrorClass::ReceiptInvalid,
    ///     code: "CYX_RCT_INVALID".to_owned(),
    ///     contract: ErrorContract::CeyxError,
    ///     contract_version: "1.0.0".to_owned(),
    ///     findings: None,
    ///     findings_omitted: None,
    ///     limit: None,
    ///     location: None,
    ///     message: "Any.".to_owned(),
    ///     request_id: Uuid::parse("01938f2a-5b6c-7d8e-9f01-23456789abcd").unwrap(),
    ///     retried: None,
    ///     retry_after_seconds: None,
    ///     source: ErrorSource::Ceyx,
    ///     upstream: None,
    /// };
    /// let timing = PanelResultTiming { ceyx_ms: zero, waited_ms: zero };
    /// let tail = ResultTail::Failed { error: Box::new(error), timing };
    /// let refused = CallFrames::new(1).unwrap().tail(AskPosition(0), &tail);
    /// assert_eq!(refused, Err(FrameRefusal::OutOfOrder));
    /// ```
    ///
    /// # Errors
    ///
    /// [`FrameRefusal`]: the ask is unknown, its stream is not open, or the tail is no answer or is
    /// over [`MOST_JSON_BYTES`]; the stream is then still open.
    pub fn tail(
        &mut self,
        ask: AskPosition,
        tail: &ResultTail,
    ) -> Result<Vec<Frame>, FrameRefusal> {
        self.expect(ask, Some(Progress::Open))?;
        if !is_answer(tail) {
            return Err(FrameRefusal::NotAnAnswer);
        }
        let frames = json_frames(FrameKind::Tail, ask, tail_payload(tail))?;
        self.progress.insert(ask, Progress::Answered);
        Ok(frames)
    }

    /// Says that `ask` was cancelled before its whole answer, not started or with its stream open
    /// (CON-9.5): nothing more is written for it, and another stream may take its place.
    ///
    /// ```
    /// use ceyx_contracts::frames::{AskPosition, CallFrames};
    ///
    /// let mut call = CallFrames::new(1).unwrap();
    /// assert!(call.end().is_err());
    /// call.cancel(AskPosition(0)).unwrap();
    /// assert_eq!(call.end().unwrap().payload(), br#"{"answered":0}"#);
    /// ```
    ///
    /// # Errors
    ///
    /// [`FrameRefusal`]: the ask is unknown, has its answer or was cancelled, or the call ended.
    pub fn cancel(&mut self, ask: AskPosition) -> Result<(), FrameRefusal> {
        self.expect(ask, Some(Progress::Open))
            .or_else(|_| self.expect(ask, None))?;
        self.progress.insert(ask, Progress::Cancelled);
        Ok(())
    }

    /// The frame that says the call is alive, when no other left for 15 seconds.
    ///
    /// ```
    /// use ceyx_contracts::frames::CallFrames;
    ///
    /// assert!(CallFrames::new(1).unwrap().beat().is_ok());
    /// ```
    ///
    /// # Errors
    ///
    /// [`FrameRefusal::OutOfOrder`] once the call ended.
    pub fn beat(&self) -> Result<Frame, FrameRefusal> {
        if self.ended {
            return Err(FrameRefusal::OutOfOrder);
        }
        frame_of(FrameKind::Beat, AskPosition(0), Vec::new())
    }

    /// The last frame of the call: how many asks were answered, the cancelled ones not counted.
    ///
    /// ```
    /// use ceyx_contracts::frames::CallFrames;
    ///
    /// assert!(CallFrames::new(0).unwrap().end().is_ok());
    /// assert!(CallFrames::new(1).unwrap().end().is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// [`FrameRefusal::OutOfOrder`] while an ask is neither answered nor cancelled, or once the call
    /// ended.
    pub fn end(&mut self) -> Result<Frame, FrameRefusal> {
        let answered = self.count(Progress::Answered);
        let settled = answered + self.count(Progress::Cancelled);
        if self.ended || u32::try_from(settled) != Ok(self.asks) {
            return Err(FrameRefusal::OutOfOrder);
        }
        let frame = frame_of(FrameKind::End, AskPosition(0), end_payload(answered))?;
        self.ended = true;
        Ok(frame)
    }

    /// How many asks are at `progress`.
    fn count(&self, progress: Progress) -> usize {
        let asks = self.progress.values();
        asks.filter(|state| **state == progress).count()
    }

    /// Refuses an ask the call does not have, or that is not where `progress` says.
    fn expect(&self, ask: AskPosition, progress: Option<Progress>) -> Result<(), FrameRefusal> {
        if ask.0 >= self.asks {
            return Err(FrameRefusal::UnknownAsk);
        }
        if self.ended || self.progress.get(&ask).copied() != progress {
            return Err(FrameRefusal::OutOfOrder);
        }
        Ok(())
    }
}

/// The frame of `kind` for `ask` with `payload`.
fn frame_of(kind: FrameKind, ask: AskPosition, payload: Vec<u8>) -> Result<Frame, FrameRefusal> {
    Frame::new(kind, ask, payload).ok_or(FrameRefusal::TooLong)
}

/// The frames of `kind` for `ask` with the JSON `payload`: one, or, from 1 MiB, each of exactly
/// 1 MiB but the last, which is shorter and may be empty (CON-10.18).
fn json_frames(
    kind: FrameKind,
    ask: AskPosition,
    payload: Vec<u8>,
) -> Result<Vec<Frame>, FrameRefusal> {
    if payload.len() > MOST_JSON_BYTES {
        return Err(FrameRefusal::TooLong);
    }
    if payload.len() < MOST_PAYLOAD_BYTES {
        return frame_of(kind, ask, payload).map(|frame| vec![frame]);
    }
    let whole = payload.chunks_exact(MOST_PAYLOAD_BYTES);
    let last = whole.remainder();
    whole
        .chain(std::iter::once(last))
        .map(|part| frame_of(kind, ask, part.to_vec()))
        .collect()
}
