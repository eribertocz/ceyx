//! The frames of one call, in the order the browser reads them (CON-32.3).

use std::collections::BTreeMap;

use super::answer::{ResultHead, ResultTail, end_payload, head_payload, tail_payload};
use super::frame::{AskPosition, Frame, FrameKind, MOST_PAYLOAD_BYTES};
use crate::document::canonical_bytes;
use crate::generated::{PanelResultDocument, write_panel_result};

/// The most asks whose rows travel at once (CON-32.3, PRF-3.15).
pub const MOST_OPEN_STREAMS: usize = 4;

/// The most bytes of a whole JSON payload, in however many frames it goes: 16 MiB (CON-10.18).
pub const MOST_JSON_BYTES: usize = 16 * MOST_PAYLOAD_BYTES;

/// A frame that cannot be written: a defect of the caller, and nothing of the call changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameRefusal {
    /// The call has no ask at this position.
    UnknownAsk,
    /// The frame does not follow the ones before it: the ask has its answer or has no `head`, or
    /// the call ended.
    OutOfOrder,
    /// [`MOST_OPEN_STREAMS`] asks are open already.
    TooManyStreams,
    /// The payload is over [`MOST_JSON_BYTES`].
    TooLong,
}

/// How far an ask is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Progress {
    /// Its `head` was written, and not its `tail`.
    Open,
    /// It has its answer.
    Answered,
}

/// Writes the frames of one call.
#[derive(Debug)]
pub struct CallFrames {
    /// The number of asks of the call.
    asks: u32,
    /// The asks that have a frame.
    progress: BTreeMap<AskPosition, Progress>,
    /// Whether `end` was written.
    ended: bool,
}

impl CallFrames {
    /// The frames of a call of `asks` asks, none written.
    ///
    /// ```
    /// use ceyx_contracts::frames::CallFrames;
    ///
    /// let mut call = CallFrames::new(0);
    /// assert!(call.end().is_ok());
    /// assert!(call.beat().is_err());
    /// ```
    #[must_use]
    pub const fn new(asks: u32) -> Self {
        Self {
            asks,
            progress: BTreeMap::new(),
            ended: false,
        }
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
    ///     receipts: None,
    ///     rows: None,
    ///     sequence: zero,
    ///     state: PanelResultState::WaitingForFilter,
    ///     then: None,
    ///     timing: PanelResultTiming { ceyx_ms: zero, waited_ms: zero },
    ///     waiting_for: ceyx_contracts::document::Identifier::parse("region").map(|id| vec![id]),
    /// };
    /// let mut call = CallFrames::new(1);
    /// let frames = call.result(AskPosition(0), &document).unwrap();
    /// assert_eq!(frames[0].kind(), FrameKind::Result);
    /// assert!(call.result(AskPosition(0), &document).is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// [`FrameRefusal`]: the ask is unknown or has a frame, or the document is over
    /// [`MOST_JSON_BYTES`].
    pub fn result(
        &mut self,
        ask: AskPosition,
        document: &PanelResultDocument,
    ) -> Result<Vec<Frame>, FrameRefusal> {
        self.expect(ask, None)?;
        let payload = canonical_bytes(&write_panel_result(document));
        let frames = json_frames(FrameKind::Result, ask, payload)?;
        self.progress.insert(ask, Progress::Answered);
        Ok(frames)
    }

    /// Opens the stream of `ask` with `head`.
    ///
    /// ```
    /// use ceyx_contracts::document::{Identifier, SafeInteger};
    /// use ceyx_contracts::frames::{AskPosition, CallFrames, ResultHead};
    /// use ceyx_contracts::generated::PanelResultPart;
    ///
    /// let head = ResultHead {
    ///     ask: "a1".to_owned(),
    ///     panel: Identifier::parse("sales").unwrap(),
    ///     part: PanelResultPart::Values,
    ///     sequence: SafeInteger::new(1).unwrap(),
    ///     columns: Vec::new(),
    /// };
    /// let mut call = CallFrames::new(1);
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
        let open = self.progress.values();
        if open.filter(|state| **state == Progress::Open).count() >= MOST_OPEN_STREAMS {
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
    /// let refused = CallFrames::new(1).rows(AskPosition(0), vec![1, 2]);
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
    /// let refused = CallFrames::new(1).tail(AskPosition(0), &tail);
    /// assert_eq!(refused, Err(FrameRefusal::OutOfOrder));
    /// ```
    ///
    /// # Errors
    ///
    /// [`FrameRefusal`]: the ask is unknown, its stream is not open, or the tail is over
    /// [`MOST_JSON_BYTES`]; the stream is then still open.
    pub fn tail(
        &mut self,
        ask: AskPosition,
        tail: &ResultTail,
    ) -> Result<Vec<Frame>, FrameRefusal> {
        self.expect(ask, Some(Progress::Open))?;
        let frames = json_frames(FrameKind::Tail, ask, tail_payload(tail))?;
        self.progress.insert(ask, Progress::Answered);
        Ok(frames)
    }

    /// The frame that says the call is alive, when no other left for 15 seconds.
    ///
    /// ```
    /// use ceyx_contracts::frames::CallFrames;
    ///
    /// assert!(CallFrames::new(1).beat().is_ok());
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

    /// The last frame of the call: how many asks were answered.
    ///
    /// ```
    /// use ceyx_contracts::frames::CallFrames;
    ///
    /// assert!(CallFrames::new(0).end().is_ok());
    /// assert!(CallFrames::new(1).end().is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// [`FrameRefusal::OutOfOrder`] while an ask has no answer, or once the call ended.
    pub fn end(&mut self) -> Result<Frame, FrameRefusal> {
        let answered = self.progress.values();
        let answered = answered
            .filter(|state| **state == Progress::Answered)
            .count();
        if self.ended || u32::try_from(answered) != Ok(self.asks) {
            return Err(FrameRefusal::OutOfOrder);
        }
        let frame = frame_of(FrameKind::End, AskPosition(0), end_payload(self.asks))?;
        self.ended = true;
        Ok(frame)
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
