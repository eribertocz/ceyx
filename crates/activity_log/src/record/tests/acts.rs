//! Recording the acts of 0.5.0: first, once, within the limits, holding no business data
//! (STO-8.1, CON-15.1, CON-15.2, CON-15.4, CON-15.7, CON-15.8, CON-15.14, CON-15.16,
//! CON-15.17).

use ceyx_contracts::document::{Node, SafeInteger};
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterSeconds};
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordActingCommand, ActivityRecordActingKind, ActivityRecordDoor,
    ActivityRecordOutcome,
};

use super::{act_of, person, recorder, records};
use crate::chain::tests::{MemoryStore, Ports, step_name};
use crate::record::{Change, Door, Ended, ProgramName, RecordedAct};

/// A node of one member `name` with the text `value`.
fn member(name: &str, value: &str) -> Node {
    Node::Object(vec![(name.to_owned(), Node::Text(value.to_owned()))])
}

#[tokio::test]
async fn con_15_1_con_15_8_con_15_17_each_act_of_0_5_0_through_the_browser_gives_one_record() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    for act in RecordedAct::ALL {
        let given = act_of(act, Some("01938f2a-0000-7000-8000-0000000000f1"));
        if act.has_item_step() {
            recorder.attempted(&given).await.unwrap();
        } else {
            recorder.ended(&given, Ended::Done).await.unwrap();
        }
    }
    let written = records(&store).await;
    assert_eq!(written[0].act, ActivityRecordAct::ChainOpened);
    let acts: Vec<ActivityRecordAct> = written[1..].iter().map(|record| record.act).collect();
    let expected: Vec<ActivityRecordAct> = RecordedAct::ALL.iter().map(|act| act.act()).collect();
    assert_eq!(acts, expected);
    assert!(
        written[1..]
            .iter()
            .all(|record| record.door == ActivityRecordDoor::Browser)
    );
    assert!(
        written
            .iter()
            .all(|record| record.act != ActivityRecordAct::Delete || record.object.is_some())
    );
}

#[tokio::test]
async fn con_15_4_an_act_on_an_item_is_recorded_attempted_and_answers_its_record_id() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let record_id = recorder
        .attempted(&act_of(
            RecordedAct::CreateFolder,
            Some("01938f2a-0000-7000-8000-0000000000f1"),
        ))
        .await
        .unwrap();
    let written = records(&store).await;
    assert_eq!(written[1].outcome, ActivityRecordOutcome::Attempted);
    assert_eq!(written[1].record_id, record_id);
    let signed_in = act_of(RecordedAct::SignIn, None);
    assert_eq!(
        recorder.attempted(&signed_in).await.unwrap_err(),
        Failure::internal()
    );
}

#[tokio::test]
async fn con_15_4_storage_refusing_the_record_of_create_folder_answers_act_unavailable() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    store.fail_next_create_of(&step_name("2026-06-30", 1));
    let failure = recorder
        .attempted(&act_of(
            RecordedAct::CreateFolder,
            Some("01938f2a-0000-7000-8000-0000000000f1"),
        ))
        .await
        .unwrap_err();
    assert_eq!(failure.code_text(), "CYX_ACT_UNAVAILABLE");
    assert_eq!(failure.retry_after_seconds(), RetryAfterSeconds::new(5));
}

#[tokio::test]
async fn con_15_4_an_act_without_an_item_step_is_written_once_with_its_final_outcome() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    recorder
        .ended(&act_of(RecordedAct::SignOut, None), Ended::Done)
        .await
        .unwrap();
    let failure = Failure::new(ErrorCode::STO_CORRUPT);
    recorder
        .ended(&act_of(RecordedAct::SignIn, None), Ended::Failed(&failure))
        .await
        .unwrap();
    let written = records(&store).await;
    assert_eq!(written.len(), 3);
    assert_eq!(written[1].outcome, ActivityRecordOutcome::Done);
    assert_eq!(written[1].error, None);
    assert_eq!(written[2].outcome, ActivityRecordOutcome::Failed);
    assert_eq!(written[2].error.as_deref(), Some("CYX_STO_CORRUPT"));
    let rename = act_of(
        RecordedAct::Rename,
        Some("01938f2a-0000-7000-8000-0000000000f1"),
    );
    assert_eq!(
        recorder.ended(&rename, Ended::Done).await.unwrap_err(),
        Failure::internal()
    );
}

#[tokio::test]
async fn con_15_7_the_program_door_names_the_program_and_a_person_actor_its_person_only() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let mut given = act_of(RecordedAct::SignIn, None);
    given.door = Door::Program(ProgramName::new("report-builder").unwrap());
    recorder.ended(&given, Ended::Done).await.unwrap();
    let written = &records(&store).await[1];
    assert_eq!(written.door, ActivityRecordDoor::Program);
    assert_eq!(written.program.as_deref(), Some("report-builder"));
    assert_eq!(written.actor.kind, ActivityRecordActingKind::Person);
    assert_eq!(written.actor.person.as_ref(), Some(&person(1)));
    assert_eq!(
        (written.actor.server.as_ref(), written.actor.command),
        (None, None)
    );
    assert_eq!(ProgramName::new(""), None);
    assert_eq!(ProgramName::new(&"p".repeat(201)), None);
}

#[tokio::test]
async fn con_15_14_a_change_over_4_kib_or_a_record_over_16_kib_is_not_written() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let mut given = act_of(
        RecordedAct::Rename,
        Some("01938f2a-0000-7000-8000-0000000000f1"),
    );
    given.change = Change {
        before: Some(member("name", &"n".repeat(4_100))),
        after: Some(member("name", "Sales")),
    };
    assert_eq!(
        recorder.attempted(&given).await.unwrap_err(),
        Failure::internal()
    );
    given.change.before = Some(member("name", &"n".repeat(4_000)));
    given.change.after = Some(member("name", &"m".repeat(4_000)));
    given.object = Some(crate::record::ActedOn::Item {
        kind: ceyx_contracts::generated::ActivityRecordActedOnKind::Dashboard,
        id: "i".repeat(512),
        version: None,
    });
    assert!(recorder.attempted(&given).await.is_ok());
    assert_eq!(store.names().len(), 1);
}

#[tokio::test]
async fn con_15_16_con_15_2_a_rename_holds_before_and_after_and_no_other_data() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let mut given = act_of(
        RecordedAct::RenameFolder,
        Some("01938f2a-0000-7000-8000-0000000000f1"),
    );
    given.change = Change {
        before: Some(member("name", "Sales")),
        after: Some(member("name", "Revenue")),
    };
    recorder.attempted(&given).await.unwrap();
    recorder
        .ended(&act_of(RecordedAct::SignIn, None), Ended::Done)
        .await
        .unwrap();
    let written = records(&store).await;
    assert_eq!(
        written[1].before.as_ref().map(|before| &before.as_read),
        Some(&member("name", "Sales"))
    );
    assert_eq!(
        written[1].after.as_ref().map(|after| &after.as_read),
        Some(&member("name", "Revenue"))
    );
    assert_eq!(
        (written[2].before.as_ref(), written[2].after.as_ref()),
        (None, None)
    );
    assert_eq!(written[1].receipts, None);
}

#[tokio::test]
async fn sto_8_1_records_given_at_once_are_each_written_and_answered() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let acts: Vec<_> = (0..20).map(|_| act_of(RecordedAct::SignIn, None)).collect();
    let all = acts.iter().map(|act| recorder.ended(act, Ended::Done));
    let outcomes = futures_of(all).await;
    assert!(outcomes.iter().all(Result::is_ok));
    let written = records(&store).await;
    assert_eq!(written.len(), 21);
    crate::chain::tests::assert_linked(&written);
}

/// Runs every future of `all` at once and answers their outcomes in order.
async fn futures_of<F: std::future::Future>(all: impl Iterator<Item = F>) -> Vec<F::Output> {
    let mut set = Vec::new();
    for future in all {
        set.push(Box::pin(future));
    }
    let mut outcomes = Vec::new();
    let joined = join_all(set).await;
    outcomes.extend(joined);
    outcomes
}

/// Polls every future of `futures` until each is ready.
async fn join_all<F: std::future::Future + Unpin>(mut futures: Vec<F>) -> Vec<F::Output> {
    let mut outcomes: Vec<Option<F::Output>> = futures.iter().map(|_| None).collect();
    std::future::poll_fn(|context| {
        let mut pending = false;
        for (place, future) in futures.iter_mut().enumerate() {
            if outcomes[place].is_some() {
                continue;
            }
            match std::pin::Pin::new(future).poll(context) {
                std::task::Poll::Ready(outcome) => outcomes[place] = Some(outcome),
                std::task::Poll::Pending => pending = true,
            }
        }
        if pending {
            std::task::Poll::Pending
        } else {
            std::task::Poll::Ready(())
        }
    })
    .await;
    outcomes.into_iter().map(Option::unwrap).collect()
}

#[tokio::test]
async fn con_15_7_adm_7_16_the_records_a_command_removed_have_the_operator_and_the_command() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let command = ActivityRecordActingCommand::StorageClean;
    recorder(&ports, &store)
        .records_removed_by(command, 7)
        .await
        .unwrap();
    let written = records(&store).await;
    let removed = written.last().unwrap();
    assert_eq!(removed.act, ActivityRecordAct::RecordsRemoved);
    assert_eq!(removed.actor.kind, ActivityRecordActingKind::Operator);
    assert_eq!(removed.actor.command, Some(command));
    assert_eq!(removed.door, ActivityRecordDoor::Command);
    assert_eq!(removed.outcome, ActivityRecordOutcome::Done);
    assert_eq!(removed.count.map(SafeInteger::get), Some(7));
}

#[tokio::test]
async fn con_15_4_con_15_17_a_download_is_written_done_and_a_publish_and_a_restore_attempted() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let download = act_of(RecordedAct::DownloadDefinition, Some("e_sales"));
    recorder.ended(&download, Ended::Done).await.unwrap();
    assert_eq!(
        recorder.attempted(&download).await.unwrap_err(),
        Failure::internal()
    );
    for act in [RecordedAct::Publish, RecordedAct::Restore] {
        let act = act_of(act, Some("e_sales"));
        recorder.attempted(&act).await.unwrap();
        let ended = recorder.ended(&act, Ended::Done).await;
        assert_eq!(ended.unwrap_err(), Failure::internal());
    }
    let written = records(&store).await;
    let outcomes: Vec<_> = written[1..].iter().map(|record| record.outcome).collect();
    assert_eq!(
        outcomes,
        [
            ActivityRecordOutcome::Done,
            ActivityRecordOutcome::Attempted,
            ActivityRecordOutcome::Attempted
        ]
    );
}
