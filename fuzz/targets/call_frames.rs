//! `CallFrames` of Contracts: any order of what a call may say, with any rows and with payloads
//! around the sizes that split them (CON-32.2, CON-10.18). A model of the order says what each act
//! must give: its refusal, or the bytes, which the reader below puts together again knowing only the
//! 9 bytes of a header. The browser has the reader that ships, whose tests give it damaged bytes.
//! The first byte of the input chooses how much it may ask for, and each 3 after it are an act, an
//! ask and a size.
#![no_main]

use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::frames::{
    AskPosition, CallFrames, Frame, FrameRefusal, MOST_JSON_BYTES, MOST_OPEN_STREAMS,
    MOST_PAYLOAD_BYTES, ResultHead, ResultTail, StreamPart, StreamState, VerifiedTail,
};
use ceyx_contracts::generated::{
    ErrorClass, ErrorContract, ErrorDocument, ErrorSource, PanelResultConfidence,
    PanelResultContract, PanelResultDocument, PanelResultPart, PanelResultReceipt,
    PanelResultReceiptRole, PanelResultState, PanelResultTiming, Uuid,
};
use libfuzzer_sys::fuzz_target;

/// The asks of the call: more than may be open at once.
const ASKS: usize = 6;

/// The bytes the first sizes add to a payload: around none, 1 MiB and the whole bound. Any other size
/// adds as many bytes as its number.
const SIZES: [usize; 10] = [
    0,
    1,
    2,
    300,
    MOST_PAYLOAD_BYTES - 300,
    MOST_PAYLOAD_BYTES - 1,
    MOST_PAYLOAD_BYTES,
    MOST_PAYLOAD_BYTES + 1,
    MOST_JSON_BYTES - 300,
    MOST_JSON_BYTES,
];

/// The identifier of the request of every error.
const REQUEST: &str = "01938f2a-5b6c-7d8e-9f01-23456789abcd";

/// The most bytes the acts of one input ask for, so that it is short: room for one payload over the
/// whole bound in one input of 16, by its first byte, and for a few of 1 MiB in the others.
const fn most_asked(first: u8) -> usize {
    if first.is_multiple_of(16) {
        MOST_JSON_BYTES + 2 * MOST_PAYLOAD_BYTES
    } else {
        3 * MOST_PAYLOAD_BYTES
    }
}

/// How far an ask is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Progress {
    /// It has no frame.
    Waiting,
    /// Its stream is open, and this many bytes of rows were written.
    Open(usize),
    /// It has its answer.
    Answered,
    /// It was cancelled.
    Cancelled,
}

/// What an act asks for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Act {
    /// A whole answer.
    Result,
    /// The start of a stream.
    Head,
    /// The next rows of a stream.
    Rows,
    /// The end of a stream that was verified.
    Verified,
    /// The end of a stream that failed.
    Failed,
    /// The ask is cancelled.
    Cancel,
    /// The call is alive.
    Beat,
    /// The call ends.
    End,
}

/// Every act, chosen by a byte.
const ACTS: [Act; 8] = [
    Act::Result,
    Act::Head,
    Act::Rows,
    Act::Verified,
    Act::Failed,
    Act::Cancel,
    Act::Beat,
    Act::End,
];

/// The order of a call, as CON-32.2 to CON-32.4 say it.
struct Model {
    /// How far each ask is.
    asks: [Progress; ASKS],
    /// Whether the call ended.
    ended: bool,
}

impl Model {
    /// How many asks are as `is` says.
    fn count(&self, is: fn(&Progress) -> bool) -> usize {
        self.asks.iter().filter(|progress| is(progress)).count()
    }

    /// Why `act` for `ask` is refused, but for its size.
    fn refusal(&self, act: Act, ask: usize) -> Option<FrameRefusal> {
        let settled =
            |progress: &Progress| matches!(progress, Progress::Answered | Progress::Cancelled);
        let in_order = |is_in_order: bool| (!is_in_order).then_some(FrameRefusal::OutOfOrder);
        if act == Act::Beat {
            return in_order(!self.ended);
        }
        if act == Act::End {
            return in_order(!self.ended && self.count(settled) == ASKS);
        }
        let Some(progress) = self.asks.get(ask) else {
            return Some(FrameRefusal::UnknownAsk);
        };
        let (waits, is_open) = (
            *progress == Progress::Waiting,
            matches!(progress, Progress::Open(_)),
        );
        let open = self.count(|progress| matches!(progress, Progress::Open(_)));
        match act {
            _ if self.ended => Some(FrameRefusal::OutOfOrder),
            Act::Head if waits && open == MOST_OPEN_STREAMS => Some(FrameRefusal::TooManyStreams),
            Act::Result | Act::Head => in_order(waits),
            Act::Cancel => in_order(waits || is_open),
            _ => in_order(is_open),
        }
    }

    /// Moves `ask` as `act`, which was written with `size` more bytes, says.
    fn follow(&mut self, act: Act, ask: usize, size: usize) {
        self.ended |= act == Act::End;
        if let Some(progress) = self.asks.get_mut(ask) {
            *progress = match (act, *progress) {
                (Act::Head, _) => Progress::Open(0),
                (Act::Rows, Progress::Open(written)) => Progress::Open(written + size),
                (Act::Result | Act::Verified | Act::Failed, _) => Progress::Answered,
                (Act::Cancel, _) => Progress::Cancelled,
                (_, same) => same,
            };
        }
    }
}

/// `size` bytes of rows of `ask` from its byte `from`, each of which tells its place.
fn rows(ask: usize, from: usize, size: usize) -> Vec<u8> {
    (from..from + size)
        .map(|at| (at ^ (at >> 8) ^ (at >> 16) ^ (ask * 37)).to_le_bytes()[0])
        .collect()
}

/// The payload `frames` carry for `ask`, all of the kind `kind` and cut as CON-10.18 says, or, for
/// rows, in frames of at most 1 MiB that are never empty.
fn payload(frames: Vec<Frame>, kind: u8, ask: usize) -> Vec<u8> {
    let last = frames.len().saturating_sub(1);
    let mut whole = Vec::new();
    for (index, frame) in frames.into_iter().enumerate() {
        let header = frame.header();
        let number = |at: usize| {
            header[at..at + 4]
                .iter()
                .fold(0, |number, byte| number << 8 | usize::from(*byte))
        };
        let length = frame.payload().len();
        assert_eq!((header[0], number(1), number(5)), (kind, ask, length));
        assert!(length <= MOST_PAYLOAD_BYTES);
        assert!(index == last || length == MOST_PAYLOAD_BYTES);
        assert!(index < last || kind == 3 || length < MOST_PAYLOAD_BYTES);
        assert!(kind != 3 || length > 0);
        whole.extend(frame.into_payload());
    }
    whole
}

/// What the call gave, and the kind and the bytes it must have written.
type Written = (Result<Vec<Frame>, FrameRefusal>, u8, Vec<u8>);

/// What the call writes for `act` of `ask` with `size` more bytes, and the kind and the bytes it must
/// write. `None` only when an invented value has no form, which never happens.
fn write(
    call: &mut CallFrames,
    act: Act,
    ask: usize,
    (from, answered, size): (usize, usize, usize),
) -> Option<Written> {
    let position = AskPosition(u32::try_from(ask).ok()?);
    let long = "x".repeat(if act == Act::Rows { 0 } else { size });
    let one = |frame: Result<Frame, FrameRefusal>| frame.map(|frame| vec![frame]);
    Some(match act {
        Act::Result => {
            let (document, text) = result(long)?;
            (call.result(position, &document), 1, text.into_bytes())
        }
        Act::Head => {
            let (head, text) = head(long)?;
            (call.head(position, &head), 2, text.into_bytes())
        }
        Act::Rows => {
            let bytes = rows(ask, from, size);
            (call.rows(position, bytes.clone()), 3, bytes)
        }
        Act::Verified => {
            let (tail, text) = verified(long)?;
            (call.tail(position, &tail), 4, text.into_bytes())
        }
        Act::Failed => {
            let (tail, text) = failed(long)?;
            (call.tail(position, &tail), 4, text.into_bytes())
        }
        Act::Cancel => (call.cancel(position).map(|()| Vec::new()), 0, Vec::new()),
        Act::Beat => (one(call.beat()), 5, Vec::new()),
        Act::End => {
            let text = format!(r#"{{"answered":{answered}}}"#);
            (one(call.end()), 6, text.into_bytes())
        }
    })
}

/// The times of every answer, and their text.
fn timing() -> Option<PanelResultTiming> {
    Some(PanelResultTiming {
        ceyx_ms: SafeInteger::new(1)?,
        waited_ms: SafeInteger::new(2)?,
    })
}

/// An answer that waits for a filter, whose `ask` is `ask`, and its canonical text.
fn result(ask: String) -> Option<(PanelResultDocument, String)> {
    let text = format!(
        r#"{{"ask":"{ask}","contract":"ceyx.panel_result","contract_version":"1.0.0","panel":"sales","part":"values","sequence":7,"state":"waiting_for_filter","timing":{{"ceyx_ms":1,"waited_ms":2}},"waiting_for":["region"]}}"#
    );
    let document = PanelResultDocument {
        ask,
        calculated: None,
        columns: None,
        confidence: None,
        contract: PanelResultContract::CeyxPanelResult,
        contract_version: "1.0.0".to_owned(),
        data_as_of: None,
        error: None,
        fallback: None,
        filter: None,
        members: None,
        more: None,
        not_current: None,
        notices: None,
        panel: Some(Identifier::parse("sales")?),
        part: PanelResultPart::Values,
        partial: None,
        parts: None,
        receipts: None,
        rows: None,
        sequence: SafeInteger::new(7)?,
        state: PanelResultState::WaitingForFilter,
        then: None,
        timing: timing()?,
        waiting_for: Some(vec![Identifier::parse("region")?]),
    };
    Some((document, text))
}

/// A `head` whose `ask` is `ask`, and its canonical text.
fn head(ask: String) -> Option<(ResultHead, String)> {
    let text = format!(
        r#"{{"ask":"{ask}","columns":[],"contract":"ceyx.panel_result","contract_version":"1.0.0","panel":"sales","part":"block","sequence":7}}"#
    );
    let head = ResultHead {
        ask,
        panel: Identifier::parse("sales")?,
        part: StreamPart::Block,
        sequence: SafeInteger::new(7)?,
        columns: Vec::new(),
    };
    Some((head, text))
}

/// A verified `tail` whose receipt is `receipt`, and its canonical text.
fn verified(receipt: String) -> Option<(ResultTail, String)> {
    let text = format!(
        r#"{{"confidence":"verifiable","notices":[],"receipts":[{{"from_cache":false,"id":"r1","receipt":"{receipt}","role":"values"}}],"state":"ready","timing":{{"ceyx_ms":1,"waited_ms":2}},"verdict":"verified"}}"#
    );
    let tail = VerifiedTail {
        state: StreamState::Ready,
        receipts: vec![PanelResultReceipt {
            from_cache: false,
            id: "r1".to_owned(),
            receipt,
            role: PanelResultReceiptRole::Values,
        }],
        data_as_of: None,
        confidence: PanelResultConfidence::Verifiable,
        notices: Vec::new(),
        calculated: None,
        fallback: None,
        more: None,
        then: None,
        timing: timing()?,
    };
    Some((ResultTail::Verified(Box::new(tail)), text))
}

/// A failed `tail` whose error has the message `message`, and its canonical text.
fn failed(message: String) -> Option<(ResultTail, String)> {
    let text = format!(
        r#"{{"error":{{"class":"receipt_invalid","code":"CYX_RCT_INVALID","contract":"ceyx.error","contract_version":"1.0.0","message":"{message}","request_id":"{REQUEST}","source":"ceyx"}},"timing":{{"ceyx_ms":1,"waited_ms":2}},"verdict":"failed"}}"#
    );
    let error = ErrorDocument {
        accepted: None,
        available_in: None,
        class: ErrorClass::ReceiptInvalid,
        code: "CYX_RCT_INVALID".to_owned(),
        contract: ErrorContract::CeyxError,
        contract_version: "1.0.0".to_owned(),
        findings: None,
        findings_omitted: None,
        limit: None,
        location: None,
        message,
        request_id: Uuid::parse(REQUEST)?,
        retried: None,
        retry_after_seconds: None,
        source: ErrorSource::Ceyx,
        upstream: None,
    };
    let tail = ResultTail::Failed {
        error: Box::new(error),
        timing: timing()?,
    };
    Some((tail, text))
}

/// Makes `act` of `ask` with `size` more bytes, and compares what the call gives with `model`.
fn check(call: &mut CallFrames, model: &mut Model, act: Act, ask: usize, size: usize) {
    let from = match model.asks.get(ask) {
        Some(Progress::Open(written)) => *written,
        _ => 0,
    };
    let answered = model.count(|progress| *progress == Progress::Answered);
    let written = write(call, act, ask, (from, answered, size));
    assert!(written.is_some(), "an invented value has no form");
    let Some((given, kind, expected)) = written else {
        return;
    };
    let too_long = kind != 3 && expected.len() > MOST_JSON_BYTES;
    let refusal = model
        .refusal(act, ask)
        .or(too_long.then_some(FrameRefusal::TooLong));
    assert_eq!(given.as_ref().err(), refusal.as_ref());
    if let Ok(frames) = given {
        let of = if kind >= 5 { 0 } else { ask };
        assert!(payload(frames, kind, of) == expected, "other bytes");
        model.follow(act, ask, size);
    }
}

fuzz_target!(|input: &[u8]| {
    let Some((first, acts)) = input.split_first() else {
        return;
    };
    let Some(mut call) = u32::try_from(ASKS).ok().and_then(CallFrames::new) else {
        return;
    };
    let mut model = Model {
        asks: [Progress::Waiting; ASKS],
        ended: false,
    };
    let mut asked = 0;
    for act in acts.chunks_exact(3).take(64) {
        let named = usize::from(act[2] % 64);
        let size = SIZES.get(named).copied().unwrap_or(named);
        asked += size;
        if asked > most_asked(*first) {
            break;
        }
        let ask = usize::from(act[1]) % (ASKS + 1);
        let act = ACTS[usize::from(act[0]) % ACTS.len()];
        check(&mut call, &mut model, act, ask, size);
    }
});
