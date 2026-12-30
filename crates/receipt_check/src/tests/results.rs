//! The result is the one the receipt signs (RCT-2.3).

use ceyx_arrow::streams_of_tests::{every_type, zones};
use ceyx_contracts::document::AccipiterValue;

use super::vectors::{VECTORS, vector};
use super::world::{Receipts, World, cell, receipt_of, signs};
use crate::ReceiptRefusal;

#[tokio::test]
async fn rct_2_3_every_result_accipiter_publishes_is_accepted_as_it_is() {
    let world = World::new();
    for (name, _) in VECTORS {
        let vector = vector(name);
        let receipt = receipt_of(&vector, &[]);
        let verdict = world.check_result(vector, receipt.clone()).await;
        assert_eq!(verdict.unwrap().receipt(), &receipt, "{name}");
    }
}

#[tokio::test]
async fn rct_2_3_test_case_11_the_same_result_in_json_and_in_arrow_has_one_fingerprint() {
    let world = World::new();
    let (north, south, east) = (("North", Some(1_250)), ("South", None), ("East", Some(-7)));
    let streams = [
        ("empty", zones(&[]).unwrap()),
        ("one-row", zones(&[&[north]]).unwrap()),
        ("repeated-row", zones(&[&[north, north]]).unwrap()),
        ("rows-in-order", zones(&[&[north, south, east]]).unwrap()),
        ("every-type", every_type().unwrap()),
    ];
    for (name, stream) in streams {
        let receipts = Receipts::answering(Ok(Some(receipt_of(&vector(name), &[]))));
        let verdict = world.check_stream(&stream, 100, &receipts).await;
        assert!(verdict.is_ok(), "{name}: {verdict:?}");
    }
}

#[tokio::test]
async fn rct_2_6_the_same_rows_in_another_order_and_in_other_batches_are_accepted() {
    let world = World::new();
    let in_order = vector("rows-in-order");
    let receipt = receipt_of(&in_order, &[]);
    let other = vector("rows-in-another-order");
    assert_ne!(in_order.rows, other.rows);
    assert!(world.check_result(other, receipt.clone()).await.is_ok());
    let (north, south, east) = (("North", Some(1_250)), ("South", None), ("East", Some(-7)));
    for batches in [
        &[&[east, north, south][..]][..],
        &[&[south], &[], &[north], &[east]],
        &[&[east, south], &[north]],
    ] {
        let receipts = Receipts::answering(Ok(Some(receipt.clone())));
        let stream = zones(batches).unwrap();
        assert!(world.check_stream(&stream, 64, &receipts).await.is_ok());
    }
}

#[tokio::test]
async fn rct_2_3_a_result_of_other_columns_is_refused() {
    let world = World::new();
    let whole = vector("one-row");
    let receipt = receipt_of(&whole, &[]);
    let mut renamed = whole.clone();
    renamed.columns[0].name = "area".to_owned();
    let mut nullable = whole.clone();
    nullable.columns[0].nullable = true;
    let mut unsigned = whole.clone();
    unsigned.columns[1].form.signed = Some(false);
    let mut shorter = whole.clone();
    shorter.columns.pop();
    let mut without_bits = whole;
    without_bits.columns[1].form.bits = None;
    for changed in [renamed, nullable, unsigned, shorter, without_bits] {
        let verdict = world.check_result(changed, receipt.clone()).await;
        assert_eq!(verdict, Err(ReceiptRefusal::Invalid));
    }
}

#[tokio::test]
async fn rct_2_3_another_number_of_rows_is_refused() {
    let world = World::new();
    let one = vector("one-row");
    let receipt = receipt_of(&one, &[]);
    let mut none = one.clone();
    none.rows.clear();
    for other in [none, vector("repeated-row")] {
        let verdict = world.check_result(other, receipt.clone()).await;
        assert_eq!(verdict, Err(ReceiptRefusal::Invalid));
    }
    // The number the receipt says, with the fingerprint of the result.
    let other_number = receipt_of(&one, &signs(2, &one.fingerprint));
    let verdict = world.check_result(one, other_number).await;
    assert_eq!(verdict, Err(ReceiptRefusal::Invalid));
}

#[tokio::test]
async fn rct_2_3_a_null_where_none_may_be_is_refused() {
    let world = World::new();
    let mut result = vector("one-row");
    result.rows[0][0] = AccipiterValue::Null;
    let receipt = receipt_of(&result, &[]);
    let verdict = world.check_result(result, receipt).await;
    assert_eq!(verdict, Err(ReceiptRefusal::Invalid));
}

#[tokio::test]
async fn rct_2_3_a_large_result_is_added_up_by_several_workers() {
    // As many times as rows a worker takes at once, and some more.
    let world = World::new();
    let rows: Vec<_> = vec![("North", Some(1_250)); 1_000];
    let mut result = vector("one-row");
    result.rows = vec![result.rows[0].clone(); 1_000];
    let form = crate::fingerprint::RowsForm::of(&result.columns).unwrap();
    let sum = form.sum(result.rows.iter().map(Some)).unwrap();
    let signs = crate::fingerprint::Signs::Known;
    let found = crate::fingerprint::fingerprints(&result.columns, signs, &sum).unwrap();
    result.fingerprint.clone_from(&found[0]);
    let receipt = receipt_of(&result, &[]);
    assert!(world.check_result(result, receipt.clone()).await.is_ok());
    let receipts = Receipts::answering(Ok(Some(receipt)));
    let stream = zones(&[&rows[..700], &rows[700..]]).unwrap();
    assert!(world.check_stream(&stream, 4_096, &receipts).await.is_ok());
}

#[tokio::test]
async fn rct_2_3_a_value_that_is_not_written_as_accipiter_writes_it_is_refused() {
    let world = World::new();
    let whole = vector("every-type");
    let receipt = receipt_of(&whole, &[]);
    let place = |name: &str| {
        let mut columns = whole.columns.iter();
        columns.position(|column| column.name == name).unwrap()
    };
    // Each is the same value for who reads it loosely.
    for (name, value) in [
        ("large_unsigned", "+18446744073709551615"),
        ("huge_unsigned", "0340282366920938463463374607431768211455"),
        ("energy_kwh", "-1250000.5"),
        ("energy_kwh", "-01250000.50"),
        ("energy_kwh", "-125000050"),
        ("not_a_number", "nan"),
        ("day", "1969-12-031"),
        ("measured_at", "2025-11-28T00:00:00.1234560Z"),
        ("measured_at", "2025-11-28t00:00:00.123456Z"),
        ("local_at", "1969-12-31T23:59:59.999999999Z"),
        ("opens_at", "08:30:00.0"),
        ("payload", "AP8R"),
        ("payload", "AP8Q===="),
        ("meter_id", "0F8FAD5B-D9CB-469F-A165-70867728950E"),
        ("meter_id", "0f8fad5bd9cb469fa16570867728950e"),
    ] {
        let mut changed = whole.clone();
        changed.rows[0][place(name)] = cell(value);
        let verdict = world.check_result(changed, receipt.clone()).await;
        assert_eq!(verdict, Err(ReceiptRefusal::Invalid), "{name}: {value}");
    }
}
