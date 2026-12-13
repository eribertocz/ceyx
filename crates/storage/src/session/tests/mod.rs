//! The tests of sealed sessions, attempts and renewal claims (STO-7.1, STO-7.2, STO-7.6,
//! STO-7.7, SGN-4.12), one file per part.

mod claim;
mod held;
mod keys;
mod last_used;
mod names;
mod notice;
mod sealing;

use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::Node;
use ceyx_contracts::generated::{StepBody, Uuid};

use super::{SealedRead, SealedSteps, SessionIdentifier, SessionKeys};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{NewStep, SequenceName, Step, StepHolding, StepNumber, WriteOutcome};

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// The key K of the bytes 0x20 to 0x3f (test cases 38a, 46).
const KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// The key K2 of the bytes 0x40 to 0x5f (test cases 38d, 48).
const SECOND_KEY: &str = "404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f";

/// The keys of `keys.sessions` written as `values`.
fn keys(values: &[&str]) -> SessionKeys {
    let bytes: Vec<&[u8]> = values.iter().map(|value| value.as_bytes()).collect();
    SessionKeys::from_configured(&bytes).unwrap()
}

/// The session identifier of the bytes 0x00 to 0x1f (test case 38a).
fn session() -> SessionIdentifier {
    SessionIdentifier::from_bytes(std::array::from_fn(|index| u8::try_from(index).unwrap()))
}

/// The sequence of the session of 38a.
fn session_sequence() -> SequenceName {
    session().sequence().unwrap()
}

/// The clock and randomness ports and the feed identity of one test server.
struct Ports {
    /// The clock.
    clock: ManualClock,
    /// The randomness.
    randomness: ScriptedRandomness,
    /// The feed identity.
    server: Uuid,
}

impl Ports {
    /// The ports of server `seed`.
    fn new(seed: u32) -> Self {
        let bytes = (0..200_000_u32)
            .map(|index| u8::try_from((index * 7 + seed * 13) % 251).unwrap())
            .collect();
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            randomness: ScriptedRandomness::new(bytes),
            server: Uuid::parse(&format!("01938f2a-0000-7000-8000-{seed:012}")).unwrap(),
        }
    }

    /// The sealed steps of this server on `store` with `keys`.
    fn steps<'a>(&'a self, store: &'a FakeStore, keys: &'a SessionKeys) -> SealedSteps<'a> {
        SealedSteps {
            store,
            keys,
            clock: &self.clock,
            randomness: &self.randomness,
            server: self.server.clone(),
        }
    }

    /// Moves the clock on by `seconds`.
    fn wait(&self, seconds: u64) {
        self.clock.advance(Duration::from_secs(seconds));
    }
}

/// A text node.
fn text(value: &str) -> Node {
    Node::Text(value.to_owned())
}

/// A state step holding an invented body labeled `label`.
fn state(label: &str) -> NewStep {
    let tree = Node::Object(vec![
        ("contract".to_owned(), text("example.session")),
        ("contract_version".to_owned(), text("1.0.0")),
        ("label".to_owned(), text(label)),
    ]);
    NewStep {
        holding: StepHolding::State(StepBody {
            contract: "example.session".to_owned(),
            contract_version: "1.0.0".to_owned(),
            as_read: tree,
        }),
        record_id: None,
        claim: None,
    }
}

/// Writes `count` state steps in `sequence` through `steps` and answers the last.
async fn write_steps(steps: &SealedSteps<'_>, sequence: &SequenceName, count: u64) -> Step {
    let mut last: Option<Step> = None;
    for number in 1..=count {
        let outcome = steps
            .write(sequence, last.as_ref(), state(&format!("step {number}")))
            .await
            .unwrap();
        let Ok(WriteOutcome::Written(step)) = outcome else {
            panic!("not written");
        };
        last = Some(step);
    }
    last.unwrap()
}

/// The object name of step `number` of `sequence`.
fn object(sequence: &SequenceName, number: u64) -> String {
    sequence
        .step_object(StepNumber::new(number).unwrap())
        .unwrap()
        .as_str()
        .to_owned()
}

/// Whether `read` is a step found.
fn found(read: &SealedRead) -> bool {
    matches!(read, SealedRead::Found(_))
}

/// The lowercase hexadecimal digits of `bytes`.
fn hexadecimal(bytes: &[u8]) -> String {
    super::names::hexadecimal(bytes)
}
