//! Which records of the log the metric of ADM-6.11 counts (REL-4.9): those of acts and refusals,
//! not the marks the log writes of itself.

use std::sync::{Arc, Mutex};

use ceyx_clock_and_randomness::ScriptedRandomness;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::ActivityRecordAct;
use ceyx_telemetry::{OtlpDestinations, OtlpExport, OtlpSendFuture, OtlpSender};

use super::{act_of, records};
use crate::chain::tests::{MemoryStore, Ports};
use crate::record::{Ended, RecordedAct, Recorder};

/// A destination that keeps the bodies it receives.
#[derive(Default)]
struct Destination(Mutex<Vec<u8>>);

impl OtlpSender for Destination {
    fn send(&self, _: String, body: Vec<u8>) -> OtlpSendFuture {
        self.0.lock().unwrap().extend(body);
        Box::pin(std::future::ready(Ok(200)))
    }
}

/// The point of a counter of `value` whose one label is `outcome`, as it is sent.
fn point(value: u64, outcome: &str) -> Vec<u8> {
    let length = u8::try_from(outcome.len()).unwrap();
    let mut bytes = vec![0x31];
    bytes.extend(value.to_le_bytes());
    bytes.extend([0x3a, length + 13, 0x0a, 7]);
    bytes.extend(b"outcome");
    bytes.extend([0x12, length + 2, 0x0a, length]);
    bytes.extend(outcome.as_bytes());
    bytes
}

#[tokio::test]
async fn rel_4_9_the_records_counted_are_those_of_acts_and_refusals_not_the_marks_of_the_log() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let destination = Arc::new(Destination::default());
    let export = OtlpExport::start(
        Arc::new(ports.clock.clone()),
        Arc::new(ScriptedRandomness::new(Vec::new())),
        Arc::clone(&destination) as Arc<dyn OtlpSender>,
        OtlpDestinations {
            metrics: Some("https://collector.test".to_owned()),
            ..OtlpDestinations::default()
        },
        "0.4.0",
    )
    .unwrap();
    let recorder = Recorder::new(ports.steps(&store), export.metrics());
    let folder = Some("01938f2a-0000-7000-8000-0000000000f1");
    let creates = act_of(RecordedAct::CreateFolder, folder);
    recorder.attempted(&creates).await.unwrap();
    for act in [RecordedAct::SignIn, RecordedAct::SignOut] {
        let act = act_of(act, None);
        recorder.ended(&act, Ended::Done).await.unwrap();
    }
    let refusal = Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND);
    recorder.refused(&creates, &refusal).await.unwrap();
    recorder.close().await.unwrap();
    export.stop().await;
    let written = records(&store).await;
    assert_eq!(written.len(), 6);
    assert_eq!(written[0].act, ActivityRecordAct::ChainOpened);
    assert_eq!(written[5].act, ActivityRecordAct::ChainClosed);
    let body = destination.0.lock().unwrap();
    // The marks are stored as done too.
    for (value, outcome) in [(1, "attempted"), (2, "done"), (1, "refused")] {
        let point = point(value, outcome);
        let is_sent = body.windows(point.len()).any(|window| window == point);
        assert!(is_sent, "{value} {outcome}");
    }
}
