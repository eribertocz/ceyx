//! The bytes the server writes are the bytes the browser reads (CON-32.2 to CON-32.4): both are
//! compared with one file, which holds a call where the frames of 4 streams alternate
//! and one more is cancelled.

use std::fmt::Write as _;

use super::super::{AskPosition, CallFrames, Frame, ResultTail, StreamState};
use super::{failed, head, partial, verified, whole};

/// The call, one frame in each line: its header in hexadecimal, then its payload, as it is when it
/// is JSON and in hexadecimal when it is rows.
const CALL: &str = include_str!("../../../../../browser/tests/contracts/frames/call.txt");

/// The frames of the call.
fn frames() -> Vec<Frame> {
    let mut call = CallFrames::new(6).unwrap();
    let ask = AskPosition;
    let mut nothing = verified();
    nothing.state = StreamState::NoResults;
    nothing.calculated = None;
    let tail = |tail| ResultTail::Verified(Box::new(tail));
    let mut frames = call.head(ask(1), &head("a2")).unwrap();
    frames.extend(call.head(ask(0), &head("a1")).unwrap());
    frames.extend(call.rows(ask(1), vec![0xff, 0xff, 0xff, 0xff, 1]).unwrap());
    frames.extend(call.head(ask(4), &head("a5")).unwrap());
    frames.extend(call.rows(ask(0), vec![2]).unwrap());
    frames.push(call.beat().unwrap());
    frames.extend(call.head(ask(3), &head("a4")).unwrap());
    frames.extend(call.result(ask(2), &whole("a3")).unwrap());
    frames.extend(call.rows(ask(3), vec![3, 4]).unwrap());
    frames.extend(call.rows(ask(1), vec![5]).unwrap());
    frames.extend(call.tail(ask(4), &tail(nothing)).unwrap());
    frames.extend(call.head(ask(5), &head("a6")).unwrap());
    frames.extend(call.rows(ask(5), vec![9]).unwrap());
    frames.extend(call.tail(ask(1), &tail(verified())).unwrap());
    call.cancel(ask(5)).unwrap();
    frames.extend(call.rows(ask(0), vec![6, 7, 8]).unwrap());
    frames.extend(call.tail(ask(3), &failed()).unwrap());
    frames.extend(call.tail(ask(0), &tail(partial())).unwrap());
    frames.push(call.end().unwrap());
    frames
}

/// `bytes` in hexadecimal.
fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").unwrap();
        text
    })
}

/// The line of `frame`.
fn line(frame: &Frame) -> String {
    let payload = if frame.kind().byte() == 3 {
        hexadecimal(frame.payload())
    } else {
        String::from_utf8(frame.payload().to_vec()).unwrap()
    };
    format!("{} {payload}", hexadecimal(&frame.header()))
}

#[test]
fn con_32_2_con_32_3_the_frames_written_are_those_the_browser_reads() {
    let written: Vec<String> = frames().iter().map(line).collect();
    let expected: Vec<&str> = CALL.lines().collect();
    assert_eq!(written, expected);
}
