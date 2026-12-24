//! The chaos of every night (PRF-9), run by the job `chaos` of the workflow `storage-load`
//! (CIN-2.1) through `just chaos`: three servers over one S3-compatible store serve the acts of
//! the library, of sessions and of the activity log, while this program kills them, cuts the
//! store, makes it slow, makes it fail or lose its answers, and moves their clocks.
//!
//! Every choice comes from one seed, printed first: the same seed breaks the same things in the
//! same order (PRF-9.2). After each breakage, once the store answers, everything of PRF-9.3 is
//! looked at; the first thing that does not hold ends the night, which then names its seed and
//! what repeats it.
//!
//! - `breakage`: what is broken, and the order.
//! - `store_way` and `http_message`: the way of a server to the store, where the store breaks.
//! - `ledger`: what the servers answered, and what the library must therefore hold.
//! - `people` and `shared`: who works meanwhile, and what they note.
//! - `night`: the night itself, over a `world`: the real one is `servers`.
//! - `installation`: real servers as processes, and the browser that asks them.
//!
//! Nothing it prints holds a key, a token or a session.

mod breakage;
mod dice;
mod documents;
mod http_message;
mod installation;
mod ledger;
mod night;
mod people;
#[cfg(not(test))]
mod run;
#[path = "../../../maintenance/examples/library_load/seeded.rs"]
#[expect(
    dead_code,
    reason = "the chaos draws whole numbers of 64 bits (`dice`)"
)]
mod seeded;
#[cfg(not(test))]
mod servers;
mod settings;
mod shared;
mod store_way;
mod world;

/// Runs the night of the arguments, or `ceyx` when the process is one of its servers.
#[cfg(not(test))]
fn main() -> std::process::ExitCode {
    installation::itself::as_role(run::chaos)
}

#[cfg(test)]
mod tests;
