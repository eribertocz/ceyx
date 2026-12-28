//! The bytes of a frame (CON-32.2).

use super::super::{
    AskPosition, CallFrames, Frame, FrameKind, FrameRefusal, MOST_JSON_BYTES, MOST_PAYLOAD_BYTES,
    ResultTail,
};
use super::{call_with_open, failed, head, text_of, verified, whole};
use crate::document::canonical_bytes;
use crate::generated::{PanelResultDocument, write_panel_result};

#[test]
fn con_32_2_each_kind_has_its_byte_its_ask_and_the_length_of_its_payload() {
    let mut call = CallFrames::new(120).unwrap();
    let ask = AskPosition(119);
    let first = AskPosition(0);
    let head = call.head(ask, &head("a")).unwrap().remove(0);
    let rows = call.rows(ask, vec![7, 8, 9]).unwrap().remove(0);
    let tail = call.tail(ask, &failed()).unwrap().remove(0);
    let result = call.result(first, &whole("b")).unwrap().remove(0);
    for (frame, kind, position) in [
        (&result, 1, [0, 0, 0, 0]),
        (&head, 2, [0, 0, 0, 119]),
        (&rows, 3, [0, 0, 0, 119]),
        (&tail, 4, [0, 0, 0, 119]),
    ] {
        let header = frame.header();
        let length = u32::try_from(frame.payload().len()).unwrap();
        assert_eq!(header[0], kind);
        assert_eq!(header[1..5], position);
        assert_eq!(header[5..], length.to_be_bytes());
        assert_eq!(frame.kind().byte(), kind);
    }
    assert_eq!(rows.into_payload(), [7, 8, 9]);
    assert_eq!(call.beat().unwrap().header(), [5, 0, 0, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn con_32_2_end_is_the_last_frame_and_says_how_many_asks_were_answered() {
    let mut call = CallFrames::new(1).unwrap();
    assert_eq!(call.end(), Err(FrameRefusal::OutOfOrder));
    call.result(AskPosition(0), &whole("a")).unwrap();
    let end = call.end().unwrap();
    assert_eq!(end.kind(), FrameKind::End);
    assert_eq!(end.header()[..5], [6, 0, 0, 0, 0]);
    assert_eq!(text_of(&[end]), r#"{"answered":1}"#);
}

#[test]
fn con_32_2_a_payload_has_at_most_1_mib_and_rows_over_it_are_several_frames() {
    let ask = AskPosition(0);
    let call = call_with_open(1, 1);
    assert_eq!(call.rows(ask, Vec::new()), Ok(Vec::new()));
    let whole = call.rows(ask, vec![1; MOST_PAYLOAD_BYTES]).unwrap();
    assert_eq!(whole.len(), 1);
    assert_eq!(whole[0].header()[5..], [0, 16, 0, 0]);
    let mut bytes = vec![1; MOST_PAYLOAD_BYTES];
    bytes.push(2);
    let parts = call.rows(ask, bytes).unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].payload().len(), MOST_PAYLOAD_BYTES);
    assert_eq!(parts[1].payload(), [2]);
}

/// The document of `whole` whose payload has `length` bytes.
fn of_length(length: usize) -> PanelResultDocument {
    let mut document = whole("");
    let shortest = canonical_bytes(&write_panel_result(&document)).len();
    document.ask = "x".repeat(length - shortest);
    document
}

#[test]
fn con_10_18_a_json_of_1_mib_or_more_goes_in_frames_of_1_mib_and_a_shorter_last_one() {
    const FULL: usize = MOST_PAYLOAD_BYTES;
    for (length, expected) in [
        (FULL - 1, vec![FULL - 1]),
        (FULL, vec![FULL, 0]),
        (FULL + 1, vec![FULL, 1]),
        (MOST_JSON_BYTES, [vec![FULL; 16], vec![0]].concat()),
    ] {
        let document = of_length(length);
        let frames = CallFrames::new(1)
            .unwrap()
            .result(AskPosition(0), &document);
        let frames = frames.unwrap();
        let lengths: Vec<usize> = frames.iter().map(|frame| frame.payload().len()).collect();
        assert_eq!(lengths, expected);
        assert!(
            frames
                .iter()
                .all(|frame| frame.header()[..5] == [1, 0, 0, 0, 0])
        );
        let bytes: Vec<u8> = frames.into_iter().flat_map(Frame::into_payload).collect();
        assert_eq!(bytes, canonical_bytes(&write_panel_result(&document)));
    }
}

#[test]
fn con_10_18_a_head_and_a_tail_go_in_several_frames_too() {
    let ask = AskPosition(0);
    let mut long = head("a");
    long.ask = "x".repeat(MOST_PAYLOAD_BYTES);
    let mut call = CallFrames::new(1).unwrap();
    assert_eq!(call.head(ask, &long).unwrap().len(), 2);
    let mut tail = verified();
    tail.receipts[0].receipt = "x".repeat(MOST_PAYLOAD_BYTES);
    let tail = ResultTail::Verified(Box::new(tail));
    assert_eq!(call.tail(ask, &tail).unwrap().len(), 2);
    call.end().unwrap();
}

#[test]
fn con_10_18_a_json_over_16_mib_is_refused_and_changes_nothing() {
    let ask = AskPosition(0);
    let long = || "x".repeat(MOST_JSON_BYTES);
    let mut call = CallFrames::new(1).unwrap();
    let refused = FrameRefusal::TooLong;
    assert_eq!(
        call.result(ask, &of_length(MOST_JSON_BYTES + 1)),
        Err(refused)
    );
    let mut start = head("a");
    start.ask = long();
    assert_eq!(call.head(ask, &start), Err(refused));
    let mut call = call_with_open(1, 1);
    let mut tail = verified();
    tail.receipts[0].receipt = long();
    let tail = ResultTail::Verified(Box::new(tail));
    assert_eq!(call.tail(ask, &tail), Err(refused));
    assert!(call.tail(ask, &failed()).is_ok());
}

#[test]
fn con_10_3_a_frame_shows_nothing_of_its_payload_when_printed() {
    let frame = CallFrames::new(1)
        .unwrap()
        .result(AskPosition(0), &whole("a"));
    let printed = format!("{:?}", frame.unwrap()[0]);
    assert!(printed.starts_with("Frame { kind: Result, ask: AskPosition(0), length: "));
    assert!(!printed.contains("12.50"), "{printed}");
}
