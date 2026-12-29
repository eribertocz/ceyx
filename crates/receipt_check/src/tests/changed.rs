//! One bit changed anywhere: refused (criterion of the area; RCT-2.1, RCT-2.3, RCT-2.7).

use ceyx_accipiter_client::CompactReceipt;
use ceyx_arrow::streams_of_tests::{END_BYTES, zones};
use ceyx_arrow::{ResultReader, StreamMessages};
use ceyx_contracts::document::{AccipiterNumber, AccipiterValue};

use super::vectors::{VECTORS, vector};
use super::world::{Receipts, World, receipt_of};
use crate::ReceiptRefusal;

/// Every text that `text` becomes with one bit changed.
fn with_a_bit_changed(text: &str) -> Vec<String> {
    (0..text.len() * 8)
        .filter_map(|bit| {
            let mut bytes = text.as_bytes().to_vec();
            bytes[bit / 8] ^= 1 << (bit % 8);
            String::from_utf8(bytes).ok()
        })
        .collect()
}

/// Every value that `value` becomes with one bit changed.
fn changed_values(value: &AccipiterValue) -> Vec<AccipiterValue> {
    match value {
        AccipiterValue::Null => vec![AccipiterValue::Boolean(false)],
        AccipiterValue::Boolean(value) => vec![AccipiterValue::Boolean(!value)],
        AccipiterValue::Number(number) => (0..64)
            .filter_map(|bit| {
                AccipiterNumber::new(f64::from_bits(number.get().to_bits() ^ 1 << bit))
            })
            // Of zero, the sign is no other value.
            .filter(|changed| (changed.get() + 0.0).to_bits() != (number.get() + 0.0).to_bits())
            .map(AccipiterValue::Number)
            .collect(),
        AccipiterValue::Text(text) => with_a_bit_changed(text)
            .into_iter()
            .map(AccipiterValue::Text)
            .collect(),
        AccipiterValue::List(items) => (0..items.len())
            .flat_map(|place| {
                changed_values(&items[place]).into_iter().map(move |item| {
                    let mut items = items.clone();
                    items[place] = item;
                    AccipiterValue::List(items)
                })
            })
            .collect(),
        AccipiterValue::Object(members) => (0..members.len())
            .flat_map(|place| {
                changed_values(&members[place].1)
                    .into_iter()
                    .map(move |value| {
                        let mut members = members.clone();
                        members[place].1 = value;
                        AccipiterValue::Object(members)
                    })
            })
            .collect(),
    }
}

#[tokio::test]
async fn rct_2_1_test_case_1_a_signature_with_any_bit_changed_is_refused() {
    let world = World::new();
    let receipt = receipt_of(&vector("one-row"), &[]).0;
    let start = receipt.rfind('.').unwrap() + 1;
    let (before, signature) = receipt.split_at(start);
    for changed in with_a_bit_changed(signature) {
        let receipt = CompactReceipt(format!("{before}{changed}"));
        let verdict = world.check(receipt).await;
        assert_eq!(verdict, Err(ReceiptRefusal::Invalid), "{changed}");
    }
}

#[tokio::test]
async fn rct_2_3_test_case_2_a_result_with_any_bit_of_a_value_changed_is_refused() {
    let world = World::new();
    for (name, _) in VECTORS {
        let whole = vector(name);
        let receipt = receipt_of(&whole, &[]);
        for row in 0..whole.rows.len() {
            for column in 0..whole.columns.len() {
                for value in changed_values(&whole.rows[row][column]) {
                    let mut changed = whole.clone();
                    changed.rows[row][column] = value;
                    let shown = format!("{name}: {:?}", changed.rows[row][column]);
                    let verdict = world.check_result(changed, receipt.clone()).await;
                    assert_eq!(verdict, Err(ReceiptRefusal::Invalid), "{shown}");
                }
            }
        }
    }
}

/// The columns and the rows of `stream`, which is a whole one.
fn read(stream: &[u8]) -> String {
    let mut messages = StreamMessages::default();
    let mut reader = ResultReader::default();
    let mut rows = Vec::new();
    let mut rest = stream;
    while let Some(message) = messages.next(&mut rest).unwrap() {
        if let Some(batch) = reader.read(message).unwrap() {
            rows.extend((0..batch.rows()).map(|place| batch.row(place).unwrap()));
        }
    }
    format!("{:?} {rows:?}", reader.columns())
}

#[tokio::test]
async fn rct_2_3_test_case_3_a_stream_with_any_bit_changed_is_refused_or_is_the_same_result() {
    // A bit of the padding, or of the place of a null, is of no value.
    let world = World::new();
    let whole = zones(&[&[("North", Some(1_250))]]).unwrap();
    let result = read(&whole);
    let receipts = Receipts::answering(Ok(Some(receipt_of(&vector("one-row"), &[]))));
    let mut refused = 0;
    for bit in 0..whole.len() * 8 {
        let mut changed = whole.clone();
        changed[bit / 8] ^= 1 << (bit % 8);
        match world.check_stream(&changed, whole.len(), &receipts).await {
            Ok(_) => assert_eq!(read(&changed), result, "{bit}"),
            Err(ReceiptRefusal::Invalid | ReceiptRefusal::TooLarge) => refused += 1,
            Err(other) => panic!("{bit}: {other:?}"),
        }
        assert!(bit < (whole.len() - END_BYTES) * 8 || refused > 0);
    }
    // The text, the number and the end marker, at the least.
    assert!(refused >= ("North".len() + 8 + END_BYTES) * 8);
}

#[tokio::test]
async fn rct_2_7_an_end_marker_with_any_bit_changed_is_refused_and_no_receipt_is_asked() {
    let world = World::new();
    let whole = zones(&[&[("North", Some(1_250))]]).unwrap();
    for bit in (whole.len() - END_BYTES) * 8..whole.len() * 8 {
        let mut changed = whole.clone();
        changed[bit / 8] ^= 1 << (bit % 8);
        let receipts = Receipts::answering(Ok(Some(receipt_of(&vector("one-row"), &[]))));
        let verdict = world.check_stream(&changed, 64, &receipts).await;
        assert_eq!(verdict, Err(ReceiptRefusal::Invalid), "{bit}");
        assert!(receipts.asked().is_empty(), "{bit}");
    }
}
