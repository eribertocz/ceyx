//! The streams as a sink of the follower (STO-5.11, STO-7.7): a notice `session_step` notes its
//! session.

use ceyx_contracts::generated::Uuid;
use ceyx_index::follow::FeedSink;
use ceyx_storage::feed::{FeedRecord, Notice};
use ceyx_storage::sequence::StepPlace;

use crate::streams::EventStreams;

impl FeedSink for EventStreams {
    fn record(&self, _: &Uuid, _: &StepPlace, records: &[FeedRecord]) {
        for record in records {
            if let FeedRecord::Notice(Notice::SessionStep { sequence, .. }) = record {
                self.note_step(sequence);
            }
        }
    }

    fn settled(&self, _: &StepPlace) {}
}
