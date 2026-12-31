//! The bound of a result held whole.

use ceyx_contracts::document::AccipiterValue;

use crate::{HeldResult, MOST_ROWS};

#[test]
fn con_10_14_a_result_is_held_whole_up_to_10000_rows_and_shows_no_value_when_printed() {
    let row = vec![AccipiterValue::Text("MARKED".to_owned())];
    let rows = vec![row.clone(); MOST_ROWS];
    let held = HeldResult::new(&[], &rows).unwrap();
    assert_eq!(held.rows().len(), 10_000);
    assert!(held.columns().is_empty());
    assert_eq!(format!("{held:?}"), "HeldResult { rows: 10000, .. }");
    assert_eq!(HeldResult::new(&[], &vec![row; MOST_ROWS + 1]), None);
}

#[test]
fn prf_3_4_con_10_10_a_result_of_10001_rows_has_no_calculated_column() {
    let row = vec![AccipiterValue::Null];
    assert!(HeldResult::new(&[], &vec![row.clone(); 10_000]).is_some());
    assert!(HeldResult::new(&[], &vec![row; 10_001]).is_none());
}
