//! `CallFrames` of Contracts: any order of what a call may say, with any rows and with answers
//! around the sizes that split a payload (CON-32.2, CON-10.18). What it writes is read again by the
//! reader below, which knows only the 9 bytes of a header, and must be what was asked. The browser
//! has the reader that ships, whose tests give it damaged bytes. The first byte of the input chooses
//! how much it may ask for, and each 3 after it are an act, an ask and a size.
#![no_main]

use std::collections::BTreeMap;

use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::frames::{
    AskPosition, CallFrames, Frame, FrameRefusal, MOST_JSON_BYTES, MOST_OPEN_STREAMS,
    MOST_PAYLOAD_BYTES, ResultHead, ResultTail,
};
use ceyx_contracts::generated::{
    ErrorClass, ErrorContract, ErrorDocument, ErrorSource, PanelResultPart, PanelResultTiming, Uuid,
};
use libfuzzer_sys::fuzz_target;

/// The asks of the call: more than may be open at once.
const ASKS: u32 = 6;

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

/// The most bytes the acts of one input ask for, so that it is short: room for one payload over the
/// whole bound in one input of 16, by its first byte, and for a few of 1 MiB in the others.
const fn most_asked(first: u8) -> usize {
    if first.is_multiple_of(16) {
        MOST_JSON_BYTES + 2 * MOST_PAYLOAD_BYTES
    } else {
        3 * MOST_PAYLOAD_BYTES
    }
}

/// The payloads read so far of the kinds that hold JSON, and the rows, by ask.
#[derive(Default)]
struct Read {
    /// The JSON payload of an ask that is arriving, with its kind.
    arriving: BTreeMap<u32, (u8, usize)>,
    /// The kinds whose whole payload was read, by ask, in their order.
    whole: BTreeMap<u32, Vec<u8>>,
    /// How many bytes of rows were read, by ask.
    rows: BTreeMap<u32, usize>,
}

impl Read {
    /// Reads the bytes of `frame`, its header first.
    fn frame(&mut self, frame: &Frame) {
        let header = frame.header();
        let number = |at: usize| {
            header[at..at + 4]
                .iter()
                .fold(0_u32, |number, byte| number << 8 | u32::from(*byte))
        };
        let (kind, ask, length) = (header[0], number(1), frame.payload().len());
        assert_eq!(usize::try_from(number(5)), Ok(length));
        assert!(length <= MOST_PAYLOAD_BYTES);
        match kind {
            1 | 2 | 4 => self.json(kind, ask, length),
            3 => {
                assert!(length > 0 && !self.arriving.contains_key(&ask));
                *self.rows.entry(ask).or_default() += length;
            }
            5 => assert_eq!((ask, length), (0, 0)),
            6 => assert!(self.arriving.is_empty()),
            _ => assert_eq!(kind, 0, "a kind that does not exist"),
        }
    }

    /// Reads a piece of `length` bytes of the JSON payload of `kind` for `ask`.
    fn json(&mut self, kind: u8, ask: u32, length: usize) {
        let (first, before) = self.arriving.remove(&ask).unwrap_or((kind, 0));
        assert_eq!(first, kind);
        let whole = before + length;
        assert!(whole <= MOST_JSON_BYTES);
        if length == MOST_PAYLOAD_BYTES {
            self.arriving.insert(ask, (kind, whole));
        } else {
            self.whole.entry(ask).or_default().push(kind);
        }
    }
}

/// The times of an answer.
fn timing(zero: SafeInteger) -> PanelResultTiming {
    PanelResultTiming {
        ceyx_ms: zero,
        waited_ms: zero,
    }
}

/// A `head` whose `ask` has `size` bytes.
fn head(size: usize, zero: SafeInteger) -> Option<ResultHead> {
    Some(ResultHead {
        ask: "x".repeat(size),
        panel: Identifier::parse("sales")?,
        part: PanelResultPart::Values,
        sequence: zero,
        columns: Vec::new(),
    })
}

/// A `tail` whose error has a message of `size` bytes.
fn tail(size: usize, zero: SafeInteger) -> Option<ResultTail> {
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
        message: "x".repeat(size),
        request_id: Uuid::parse("01938f2a-5b6c-7d8e-9f01-23456789abcd")?,
        retried: None,
        retry_after_seconds: None,
        source: ErrorSource::Ceyx,
        upstream: None,
    };
    Some(ResultTail::Failed {
        error: Box::new(error),
        timing: timing(zero),
    })
}

/// The frames of the act `act` for `ask` with `size` more bytes; none for a refusal, which must be
/// one the size or the order explains.
fn written(call: &mut CallFrames, act: u8, ask: AskPosition, size: usize) -> Vec<Frame> {
    let Some(zero) = SafeInteger::new(0) else {
        return Vec::new();
    };
    let frames = match act % 5 {
        0 => head(size, zero).map(|head| call.head(ask, &head)),
        1 => Some(call.rows(ask, vec![7; size])),
        2 => tail(size, zero).map(|tail| call.tail(ask, &tail)),
        3 => Some(call.beat().map(|frame| vec![frame])),
        _ => Some(call.end().map(|frame| vec![frame])),
    };
    match frames {
        Some(Ok(frames)) => frames,
        Some(Err(refusal)) => {
            assert!(refusal != FrameRefusal::TooLong || size + 300 >= MOST_JSON_BYTES);
            Vec::new()
        }
        None => Vec::new(),
    }
}

fuzz_target!(|input: &[u8]| {
    let Some((first, acts)) = input.split_first() else {
        return;
    };
    let mut call = CallFrames::new(ASKS);
    let mut read = Read::default();
    let mut rows: BTreeMap<u32, usize> = BTreeMap::new();
    let mut asked = 0;
    for act in acts.chunks_exact(3).take(64) {
        let ask = AskPosition(u32::from(act[1]) % (ASKS + 1));
        let named = usize::from(act[2] % 64);
        let size = SIZES.get(named).copied().unwrap_or(named);
        asked += size;
        if asked > most_asked(*first) {
            break;
        }
        let frames = written(&mut call, act[0], ask, size);
        if act[0] % 5 == 1 && !frames.is_empty() {
            *rows.entry(ask.0).or_default() += size;
        }
        for frame in &frames {
            read.frame(frame);
        }
        assert!(read.arriving.is_empty());
        let open = read.whole.values().filter(|kinds| **kinds == [2]).count();
        assert!(open <= MOST_OPEN_STREAMS);
    }
    assert_eq!(read.rows, rows);
    for (ask, kinds) in &read.whole {
        assert!(*ask < ASKS && (*kinds == [2] || *kinds == [2, 4]));
    }
});
