//! The streams as a sink of the follower (STO-5.11, STO-7.7): a notice `session_step` notes its
//! session, and the "done" of an act of the library notes that act (CON-14.4, CON-14.13).

use ceyx_contracts::generated::Uuid;
use ceyx_index::follow::FeedSink;
use ceyx_storage::feed::{FeedRecord, Notice, Outcome};
use ceyx_storage::sequence::StepPlace;

use crate::streams::EventStreams;

impl FeedSink for EventStreams {
    fn record(&self, _: &Uuid, _: &StepPlace, records: &[FeedRecord]) {
        for record in records {
            match record {
                FeedRecord::Notice(Notice::SessionStep { sequence, .. }) => {
                    self.note_step(sequence);
                }
                FeedRecord::Done {
                    sequence,
                    number,
                    outcome: Outcome::Done,
                } => self.note_done(&StepPlace {
                    sequence: sequence.clone(),
                    number: *number,
                }),
                _ => {}
            }
        }
    }

    fn settled(&self, _: &StepPlace) {}
}
