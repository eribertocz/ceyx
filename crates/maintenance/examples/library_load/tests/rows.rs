//! Every row at a small size, on a store in memory.

use std::time::Duration;

use super::run;
use crate::behind_row::measure_behind;
use crate::content_row::{Contents, measure_contents};
use crate::data::DataSize;
use crate::items::ItemSize;
use crate::library_rows::{measure_largest, measure_reference, write_data};
use crate::races_row::{Races, measure_races};
use crate::report::Row;
use crate::stop_kinds::Kind;
use crate::stop_row::measure_kinds;

/// The data of a test.
const SMALL: DataSize = DataSize {
    people: 1,
    shared: 15,
    in_each: 1,
};

/// Whether every one of `rows` passes; what failed is printed.
fn passes(rows: &[Row]) -> bool {
    for row in rows {
        println!("{}", row.line());
    }
    rows.iter().all(|row| row.failures.is_empty())
}

#[tokio::test(flavor = "multi_thread")]
async fn sto_12_5_sto_12_6_sto_12_7_a_server_starts_then_lists_and_searches_from_its_index() {
    let written = write_data(SMALL, ItemSize::Reference).await;
    let rows = measure_reference(&run(), written, 20).await;
    assert!(passes(&rows));
    let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "STO-12.7 without a snapshot",
            "STO-12.7 with a snapshot",
            "STO-12.5 with reference items",
            "STO-12.6 with reference items",
        ]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn sto_12_5_sto_12_6_the_largest_items_are_listed_searched_and_counted() {
    let written = write_data(SMALL, ItemSize::Largest).await;
    let rows = measure_largest(&run(), written, 20).await;
    assert!(passes(&rows));
    assert_eq!(rows.len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn sto_12_9_a_server_cut_from_the_store_is_behind_from_second_10_then_catches_up() {
    let row = measure_behind(&run(), Duration::from_secs(20)).await;
    assert!(passes(&[row]));
}

#[tokio::test(flavor = "multi_thread")]
async fn sto_12_10_sto_12_23_a_write_stopped_is_settled_and_finished_by_another_server() {
    let kinds = [
        Kind::EntryAct,
        Kind::FolderAct,
        Kind::NameClaim,
        Kind::ActivityStep,
    ];
    let row = measure_kinds(&run(), &kinds, 9).await;
    assert!(passes(&[row]));
}

#[tokio::test(flavor = "multi_thread")]
async fn sto_12_15_content_saved_again_while_it_is_removed_is_never_missing() {
    let contents = Contents {
        installations: 1,
        entries: 6,
    };
    let row = measure_contents(&run(), contents).await;
    assert!(passes(&[row]));
}

#[tokio::test(flavor = "multi_thread")]
async fn sto_12_16_one_of_two_servers_wins_a_name_and_one_of_two_moves_a_cycle() {
    let races = Races {
        installations: 1,
        in_each: 4,
    };
    let row = measure_races(&run(), races).await;
    assert!(passes(&[row]));
}
