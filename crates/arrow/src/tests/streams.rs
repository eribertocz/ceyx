//! The messages of a stream: cut anywhere, one at a time, and the end marker.

use std::sync::Arc;

use arrow::array::{ArrayRef, Int64Array, StringArray};
use arrow::datatypes::{DataType, Field};

use super::{END_BYTES, read_in_pieces, stream_of};
use crate::{MOST_MESSAGE_BYTES, ResultReader, StreamMessages, StreamRefusal};

/// A stream of `batches` batches of three rows.
fn stream(batches: i64) -> Vec<u8> {
    let fields = vec![
        Field::new("zone", DataType::Utf8, false),
        Field::new("readings", DataType::Int64, true),
    ];
    let batch = |number: i64| -> Vec<ArrayRef> {
        vec![
            Arc::new(StringArray::from(vec!["North", "", "South"])),
            Arc::new(Int64Array::from(vec![Some(number), None, Some(-number)])),
        ]
    };
    stream_of(fields, (0..batches).map(batch).collect())
}

#[test]
fn prf_3_1_a_stream_cut_anywhere_is_read_the_same() {
    let stream = stream(3);
    let whole = read_in_pieces(&stream, stream.len()).unwrap();
    assert_eq!(whole.1.len(), 9);
    for piece in [1, 2, 3, 7, 8, 9, 64, 1_000] {
        assert_eq!(read_in_pieces(&stream, piece).unwrap(), whole);
    }
}

#[test]
fn rct_2_7_a_stream_cut_before_its_end_has_no_end() {
    let stream = stream(2);
    for length in 0..stream.len() {
        let refusal = read_in_pieces(&stream[..length], 64);
        assert_eq!(refusal, Err(StreamRefusal::EndMissing), "{length}");
    }
}

#[test]
fn rct_2_7_an_end_marker_with_any_bit_changed_is_no_end() {
    let stream = stream(1);
    let start = stream.len() - END_BYTES;
    for bit in 0..END_BYTES * 8 {
        let mut changed = stream.clone();
        changed[start + bit / 8] ^= 1 << (bit % 8);
        assert!(read_in_pieces(&changed, 64).is_err(), "{bit}");
    }
}

#[test]
fn rct_2_7_nothing_follows_the_end_marker() {
    let mut stream = stream(1);
    stream.push(0);
    assert_eq!(
        read_in_pieces(&stream, 64),
        Err(StreamRefusal::NotArrow),
        "a byte after the end"
    );
}

#[test]
fn rct_2_7_an_end_marker_alone_is_no_result() {
    let stream = stream(1);
    let end = &stream[stream.len() - END_BYTES..];
    assert_eq!(read_in_pieces(end, 64), Err(StreamRefusal::NotArrow));
}

#[test]
fn rct_2_7_bytes_that_are_no_stream_are_refused() {
    let json = br#"{"contract":"accipiter.result"}"#;
    assert_eq!(read_in_pieces(json, 64), Err(StreamRefusal::NotArrow));
    for length in [-1_i32, i32::MIN, i32::MAX, 32 * 1_024 * 1_024] {
        let prefix = [[0xFF; 4], length.to_le_bytes()].concat();
        assert_eq!(read_in_pieces(&prefix, 64), Err(StreamRefusal::NotArrow));
    }
    let mut no_metadata = vec![0xFF, 0xFF, 0xFF, 0xFF, 16, 0, 0, 0];
    no_metadata.extend([0xAB; 16]);
    assert_eq!(
        read_in_pieces(&no_metadata, 64),
        Err(StreamRefusal::NotArrow)
    );
}

#[test]
fn rct_2_7_a_batch_before_the_columns_is_refused() {
    let stream = stream(1);
    let mut messages = StreamMessages::default();
    let mut rest = stream.as_slice();
    messages.next(&mut rest).unwrap().unwrap();
    let batch = messages.next(&mut rest).unwrap().unwrap();
    let refusal = ResultReader::default().read(batch).map(|_| ());
    assert_eq!(refusal, Err(StreamRefusal::NotArrow));
}

#[test]
fn prf_3_2_a_message_over_the_memory_of_a_request_is_refused_before_it_arrives() {
    let large = "x".repeat(MOST_MESSAGE_BYTES);
    let fields = vec![Field::new("text", DataType::Utf8, false)];
    let text: ArrayRef = Arc::new(StringArray::from(vec![large.as_str()]));
    let stream = stream_of(fields, vec![vec![text]]);
    // The first bytes say it: the refusal does not wait for the rest.
    let refusal = read_in_pieces(&stream[..2_048], 64);
    assert_eq!(refusal, Err(StreamRefusal::MessageTooLarge));
}

#[test]
fn prf_3_1_no_more_than_one_message_is_held() {
    let stream = stream(200);
    let mut messages = StreamMessages::default();
    let mut largest = 0;
    let mut most_held = 0;
    for mut bytes in stream.chunks(100) {
        while let Some(message) = messages.next(&mut bytes).unwrap() {
            largest = largest.max(message.0.len());
        }
        most_held = most_held.max(messages.held_bytes());
    }
    assert!(messages.is_ended());
    assert!(most_held <= largest, "{most_held} over {largest}");
    assert!(largest * 50 < stream.len());
}

#[test]
fn eng_3_10_a_message_and_a_batch_show_no_value() {
    let fields = vec![Field::new("text", DataType::Utf8, false)];
    let text: ArrayRef = Arc::new(StringArray::from(vec!["MARKED"]));
    let stream = stream_of(fields, vec![vec![text]]);
    let mut messages = StreamMessages::default();
    let mut reader = ResultReader::default();
    let mut rest = stream.as_slice();
    while let Some(message) = messages.next(&mut rest).unwrap() {
        assert!(format!("{message:?}").starts_with("StreamMessage { bytes: "));
        if let Some(batch) = reader.read(message).unwrap() {
            assert_eq!(format!("{batch:?}"), "ResultBatch { rows: 1, .. }");
            assert_eq!(batch.row(1), Err(StreamRefusal::NotArrow));
        }
    }
}
