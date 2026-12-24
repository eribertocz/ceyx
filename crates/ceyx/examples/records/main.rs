//! The records (PRF-8), run by `just records`: what Ceyx publishes of its speed and its weight,
//! measured again on this machine. `scripts/ci/check_records.py` puts each value beside the
//! best one published, `records/records.json`.
//!
//! With `counts`, only what does not depend on the load of the machine, on a tenth of the data:
//! the requests to the store of each act of the library, and the memory of the index for each
//! item. A pull request compares these (PRF-8.3). Without an argument, the times too, of a
//! running server that holds the index of 100 000 items in 10 000 folders (PRF-8.4), each the
//! median of 5 runs. With the path of the reference in `CEYX_LOAD_REFERENCE`, each of these times of
//! it too, in turns, which is what a night compares (PRF-8.3). `day` is what a program is asked for
//! by the one that measures it.
//!
//! - `library_data`: the data, from a fixed seed, by the code of the rows of STO-12.
//! - `counts` and `counted_store`: the requests and the memory; `day`: the close of a day.
//! - `programs`: the new program and the reference, and their turns.
//! - `starts`: the starts on an empty folder, one of each program after the other.
//! - `store_copy` and `site`: the store and the servers; `heaviest`: the heaviest search; `times`: the times.
//! - `measured`: a value, and the line it is printed as.
//!
//! It is given no way to try again: a slow value is printed as it was (PRF-7.6).

mod counted_store;
mod counts;
#[path = "../../../maintenance/examples/library_load/data.rs"]
#[cfg_attr(test, expect(dead_code, reason = "the tests have a size of their own"))]
mod data;
mod day;
mod heaviest;
#[path = "../chaos/installation/mod.rs"]
#[expect(
    dead_code,
    reason = "the chaos uses the rest: clocks, sign-outs, commands"
)]
mod installation;
#[path = "../../../maintenance/examples/library_load/items.rs"]
#[expect(dead_code, reason = "the largest items are of the row STO-12.6")]
mod items;
#[path = "../../../maintenance/examples/library_load/library.rs"]
mod library;
mod library_data;
mod measured;
#[path = "../../../maintenance/examples/library_load/memory_store.rs"]
#[expect(dead_code, reason = "the rows of STO-12 copy a store in memory")]
mod memory_store;
#[path = "../../../activity_log/examples/storage_load/servers.rs"]
#[expect(
    dead_code,
    reason = "only its store is used: the servers are processes"
)]
mod opened;
#[path = "../../../maintenance/examples/library_load/people.rs"]
mod people;
#[cfg(not(test))]
mod person;
mod programs;
#[cfg(not(test))]
mod run;
#[path = "../../../maintenance/examples/library_load/seeded.rs"]
mod seeded;
#[cfg(not(test))]
mod site;
mod starts;
mod store_copy;
#[path = "../../../maintenance/examples/library_load/texts.rs"]
mod texts;
#[cfg(not(test))]
mod times;

/// Measures what the arguments ask, or runs `ceyx` when the process is one of its servers.
#[cfg(not(test))]
fn main() -> std::process::ExitCode {
    installation::itself::as_role(run::records)
}

#[cfg(test)]
mod tests;
