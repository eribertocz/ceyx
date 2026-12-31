//! `publish` and `restore`: what they write, who may do them and what refuses them (CON-16.7,
//! CON-16.20, CON-16.21, CON-48.6, CON-62.7, ROL-5.1; cases 7, 8 and 34 of library-and-access and 22
//! and 23 of library-requests).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordOutcome, Identity};
use ceyx_roles::{Acting, Action, Actions, Level};
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding};

use super::super::{VersionAct, VersionRequest, read_current_draft, read_version, run_version_act};
use super::{
    Around, act, act_with, author, draft_of, imported, publish, published_of, publishing, records,
    redraft, stored, text_of,
};
use crate::entry::EntryChange;
use crate::entry::tests::{NoUses, act as entry_act, read};
use crate::folder::tests::{Someone, World, code, kept};

/// The name of the dashboard that `who` reads as the version `version` of `entry`.
async fn name_read(
    world: &World,
    who: &Someone,
    entry: &ceyx_contracts::document::Identifier,
    version: &Identity,
) -> Result<String, Failure> {
    let around = Around::default();
    let asked = (entry, version);
    let read = read_version(world.reading(), &who.viewer(), asked, around.ports()).await?;
    let text = String::from_utf8(read.bytes()).unwrap();
    let start = text.find("\"name\":\"").unwrap() + 8;
    Ok(text[start..].split('"').next().unwrap().to_owned())
}

#[tokio::test]
async fn rol_5_1_con_16_7_readers_see_the_published_version_until_the_draft_is_published() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let reader = Someone::reader("rui", &["bi-readers"]);
    let unpublished = read(&world, &reader, &entry).await.unwrap();
    assert!(unpublished.published.is_none() && unpublished.draft.is_none());
    let first = draft_of(&world, &entry).await;
    let hidden = name_read(&world, &reader, &entry, &first).await;
    assert_eq!(code(hidden), "CYX_LIB_NOT_FOUND", "a draft is no version");
    let published = publish(&world, &entry, "The first").await;
    assert_eq!(published.published.as_ref().unwrap().identity, first);
    assert!(
        published.draft.is_none(),
        "the draft is the published version"
    );
    let second = redraft(&world, &entry, "Sales 2027").await;
    let seen = read(&world, &reader, &entry).await.unwrap();
    assert_eq!(seen.published.unwrap().identity, first);
    assert_eq!(
        name_read(&world, &reader, &entry, &first).await.unwrap(),
        "Sales 2026"
    );
    let of_draft = name_read(&world, &reader, &entry, &second).await;
    assert_eq!(code(of_draft), "CYX_LIB_NOT_FOUND");
    let around = Around::default();
    let viewer = reader.viewer();
    let draft = read_current_draft(world.reading(), &viewer, &entry, around.ports()).await;
    assert_eq!(code(draft), "CYX_LIB_NOT_ALLOWED");
    publish(&world, &entry, "").await;
    let seen = read(&world, &reader, &entry).await.unwrap();
    assert_eq!(seen.published.unwrap().identity, second);
}

#[tokio::test]
async fn con_16_7_con_15_16_publishing_takes_the_mark_and_records_both_versions_and_the_note() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let first = publish(&world, &entry, "").await.published.unwrap();
    let admin = Someone::administrator();
    entry_act(&world, &admin, &entry, EntryChange::Endorse)
        .await
        .unwrap();
    let second = redraft(&world, &entry, "Sales 2027").await;
    let (_, on) = stored(&world, &entry).await;
    let published = publish(&world, &entry, "With the new year").await;
    assert!(published.endorsed.is_none());
    let (state, _) = stored(&world, &entry).await;
    let held = state.published.as_ref().unwrap();
    assert_eq!(held.note.as_deref(), Some("With the new year"));
    assert_eq!(
        (&held.at, held.by.subject.as_str()),
        (&state.changed, "ana")
    );
    assert!(state.draft.is_some(), "publishing keeps the restored draft");
    let search = state.search.unwrap();
    assert_eq!(search.texts.unwrap(), ["Summary", "Sales by region"]);
    assert_eq!(search.catalog.unwrap().len(), 2);
    let records = records(&world, ActivityRecordAct::Publish).await;
    let outcomes: Vec<_> = records.iter().map(|record| record.outcome).collect();
    assert_eq!(outcomes, [ActivityRecordOutcome::Done; 2]);
    let (last, before) = (&records[0], &records[1]);
    let object = last.object.as_ref().unwrap();
    assert_eq!(object.version.as_ref(), Some(&on));
    assert_eq!(object.id.as_deref(), Some(entry.as_str()));
    assert_eq!(
        text_of(last.before.as_ref().map(|before| &before.as_read)),
        format!("{{\"published\":\"{}\"}}", first.identity.as_str())
    );
    assert_eq!(
        text_of(last.after.as_ref().map(|after| &after.as_read)),
        format!(
            "{{\"note\":\"With the new year\",\"published\":\"{}\"}}",
            second.as_str()
        )
    );
    assert!(before.before.is_none(), "there was no version");
}

#[tokio::test]
async fn con_48_6_con_16_6_a_version_restored_is_the_draft_and_changes_nothing_a_reader_sees() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let first = publish(&world, &entry, "")
        .await
        .published
        .unwrap()
        .identity;
    let second = redraft(&world, &entry, "Sales 2027").await;
    publish(&world, &entry, "").await;
    let reader = Someone::reader("rui", &["bi-readers"]);
    let before = read(&world, &reader, &entry).await.unwrap();
    let restore = VersionAct::Restore {
        version: first.clone(),
    };
    let restored = act(&world, &author(), &entry, restore).await.unwrap();
    let draft = restored.draft.unwrap();
    assert_eq!(
        (&draft.identity, draft.by.subject.as_str()),
        (&first, "ana")
    );
    let (state, _) = stored(&world, &entry).await;
    let held = state.draft.unwrap();
    assert_eq!((held.after.get(), &held.at), (0, &state.changed));
    let after = read(&world, &reader, &entry).await.unwrap();
    assert_eq!((after.published, after.draft), (before.published, None));
    let record = &records(&world, ActivityRecordAct::Restore).await[0];
    assert_eq!(record.outcome, ActivityRecordOutcome::Done);
    for (held, version) in [
        (
            record.before.as_ref().map(|before| &before.as_read),
            &second,
        ),
        (record.after.as_ref().map(|after| &after.as_read), &first),
    ] {
        let expected = format!("{{\"draft\":\"{}\"}}", version.as_str());
        assert_eq!(text_of(held), expected);
    }
}

#[tokio::test]
async fn con_62_7_case_22_a_version_of_another_entry_is_as_one_that_exists_nowhere() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let (_, other) = {
        let finance = crate::entry::tests::folder(&world, "Finance", &[]).await;
        let file = super::file(&[("dashboard.json", super::PLAIN.as_bytes())]);
        (
            finance.clone(),
            super::import(&world, &file, &finance).await.id,
        )
    };
    publish(&world, &entry, "").await;
    let of_other = draft_of(&world, &other).await;
    let nowhere = Identity::parse(&format!("sha256:{}", "ab".repeat(32))).unwrap();
    let own_draft = redraft(&world, &entry, "Sales 2027").await;
    for version in [of_other, nowhere, own_draft] {
        let restore = VersionAct::Restore {
            version: version.clone(),
        };
        let restored = act(&world, &author(), &entry, restore).await;
        assert_eq!(code(restored), "CYX_LIB_NOT_FOUND");
        let read = name_read(&world, &author(), &entry, &version).await;
        assert_eq!(code(read), "CYX_LIB_NOT_FOUND");
    }
    assert_eq!(records(&world, ActivityRecordAct::Restore).await, []);
}

#[tokio::test]
async fn con_62_7_case_23_an_old_draft_and_an_act_that_changes_nothing() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let first = publish(&world, &entry, "")
        .await
        .published
        .unwrap()
        .identity;
    let old = redraft(&world, &entry, "Sales 2027").await;
    let restore = || VersionAct::Restore {
        version: first.clone(),
    };
    act(&world, &author(), &entry, restore()).await.unwrap();
    let before = stored(&world, &entry).await;
    let steps = world.steps("");
    let publish = |draft: &Identity| VersionAct::Publish {
        draft: draft.clone(),
        note: None,
    };
    let of_old = act(&world, &author(), &entry, publish(&old)).await;
    assert_eq!(code(of_old), "CYX_LIB_STATE_CHANGED");
    let same = act(&world, &author(), &entry, publish(&first)).await;
    assert_eq!(code(same), "CYX_LIB_WRONG_STATE");
    let again = act(&world, &author(), &entry, restore()).await;
    assert_eq!(code(again), "CYX_LIB_WRONG_STATE");
    assert_eq!(stored(&world, &entry).await, before);
    assert_eq!(world.steps(""), steps, "nothing is written nor recorded");
}

#[tokio::test]
async fn con_62_7_con_16_9_on_is_checked_before_the_version_and_the_version_before_the_state() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let (_, old) = stored(&world, &entry).await;
    publish(&world, &entry, "").await;
    let nowhere = Identity::parse(&format!("sha256:{}", "ab".repeat(32))).unwrap();
    let around = Around::default();
    let request = VersionRequest {
        entry: entry.clone(),
        on: old,
        act: VersionAct::Restore {
            version: nowhere.clone(),
        },
    };
    let (who, ports) = (author(), (around.ports(), &around as _));
    let refused = run_version_act(world.acts(), &who.requester(), &request, &NoUses, ports).await;
    assert_eq!(code(refused), "CYX_LIB_STATE_CHANGED");
    let admin = Someone::administrator();
    entry_act(&world, &admin, &entry, EntryChange::Delete)
        .await
        .unwrap();
    let missing = VersionAct::Restore { version: nowhere };
    let refused = act(&world, &admin, &entry, missing).await;
    assert_eq!(code(refused), "CYX_LIB_NOT_FOUND");
    let first = draft_of(&world, &entry).await;
    let restore = VersionAct::Restore { version: first };
    let refused = act(&world, &admin, &entry, restore).await;
    assert_eq!(code(refused), "CYX_LIB_WRONG_STATE", "in the trash bin");
    let publishing = publishing(&world, &entry, "").await;
    let hidden = act(&world, &author(), &entry, publishing).await;
    assert_eq!(
        code(hidden),
        "CYX_LIB_NOT_FOUND",
        "readers do not see the trash bin"
    );
}

#[tokio::test]
async fn con_16_7_case_8_a_draft_whose_check_does_not_pass_is_not_published() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let (before, draft) = (stored(&world, &entry).await, draft_of(&world, &entry).await);
    let around = Around {
        passes: false,
        ..Around::default()
    };
    let publish = publishing(&world, &entry, "").await;
    let refused = act_with((&world, world.acts(), &around), &author(), &entry, publish).await;
    assert_eq!(code(refused), "CYX_LIB_NOT_PUBLISHABLE");
    assert_eq!(*around.checked.lock().unwrap(), [(entry.clone(), draft)]);
    let failing = Around {
        catalog: Err(Failure::new(ErrorCode::ADM_CALL_TOO_LARGE)),
        ..Around::default()
    };
    let publish = publishing(&world, &entry, "").await;
    let refused = act_with((&world, world.acts(), &failing), &author(), &entry, publish).await;
    assert_eq!(code(refused), "CYX_ADM_CALL_TOO_LARGE");
    assert!(failing.checked.lock().unwrap().is_empty());
    assert_eq!(stored(&world, &entry).await, before);
    assert_eq!(records(&world, ActivityRecordAct::Publish).await, []);
}

#[tokio::test]
async fn con_16_20_case_7_a_program_never_publishes_nor_restores() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let first = publish(&world, &entry, "")
        .await
        .published
        .unwrap()
        .identity;
    redraft(&world, &entry, "Sales 2027").await;
    let mut program = author();
    let scopes = Actions::of([Action::View, Action::Edit, Action::Publish]);
    program.acting = Acting::Program(kept(scopes));
    for asked in [
        publishing(&world, &entry, "").await,
        VersionAct::Restore { version: first },
    ] {
        let refused = act(&world, &program, &entry, asked).await;
        assert_eq!(code(refused), "CYX_LIB_PROGRAM_NOT_ALLOWED");
    }
}

#[tokio::test]
async fn con_16_21_case_34_a_member_of_a_group_that_lost_edit_a_second_before_is_refused() {
    let world = World::new().await;
    let (sales, entry) = imported(&world).await;
    let around = Around::default();
    let asked = publishing(&world, &entry, "").await;
    let left = [("sales", Level::View), ("bi-readers", Level::View)];
    crate::folder::tests::grants::grant(&world, &sales, &left).await;
    world.clock.advance(std::time::Duration::from_secs(1));
    let refused = act_with((&world, world.acts(), &around), &author(), &entry, asked).await;
    assert_eq!(code(refused), "CYX_LIB_NOT_ALLOWED");
    assert!(around.checked.lock().unwrap().is_empty());
    let (state, _) = stored(&world, &entry).await;
    assert_eq!(published_of(&state), None);
    let stranger = Someone::author("eva", &["finance"]);
    let asked = publishing(&world, &entry, "").await;
    let hidden = act(&world, &stranger, &entry, asked).await;
    assert_eq!(code(hidden), "CYX_LIB_NOT_FOUND");
}

#[tokio::test]
async fn sto_6_2_con_48_6_a_draft_with_edits_is_published_whole_and_restored_over() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let first = publish(&world, &entry, "")
        .await
        .published
        .unwrap()
        .identity;
    save_note(&world, &entry, 1, "Edited once").await;
    let around = Around::default();
    let who = author();
    let name = || async {
        let viewer = who.viewer();
        let draft = read_current_draft(world.reading(), &viewer, &entry, around.ports()).await;
        String::from_utf8(draft.unwrap().bytes()).unwrap()
    };
    let edited = name().await;
    assert!(edited.contains("\"name\":\"Edited once\""), "{edited}");
    let digest =
        ceyx_contracts::document::DocumentIdentity::of(edited.as_bytes(), &ceyx_crypto::sha256);
    let publish = VersionAct::Publish {
        draft: Identity::parse(digest.as_str()).unwrap(),
        note: None,
    };
    let published = act(&world, &who, &entry, publish).await.unwrap();
    assert_eq!(
        published.published.unwrap().identity.as_str(),
        digest.as_str()
    );
    let content = format!("content/{}/", &digest.as_str()[7..]);
    assert_eq!(
        world.store.count(&content),
        1,
        "the bytes are written as content"
    );
    let restore = VersionAct::Restore { version: first };
    act(&world, &who, &entry, restore).await.unwrap();
    assert_eq!(stored(&world, &entry).await.0.draft.unwrap().after.get(), 1);
    assert!(name().await.contains("\"name\":\"Sales 2026\""));
}

/// Saves as the step `number` of the draft of `entry` an edit whose note is `note`.
async fn save_note(
    world: &World,
    entry: &ceyx_contracts::document::Identifier,
    number: u64,
    note: &str,
) {
    use ceyx_contracts::document::{DocumentLimits, MaxDepth, MaxDocumentBytes};
    use ceyx_contracts::generated::StepBody;

    assert_eq!(number, 1, "only the first edit names a snapshot here");
    let (state, _) = stored(world, entry).await;
    let snapshot = &state.first_version.sha256;
    let text = format!(
        "{{\"contract\":\"ceyx.edit\",\"contract_version\":\"1.0.0\",\"dashboard\":\"{}\",\
         \"base\":\"sha256:{snapshot}\",\"note\":\"{note}\",\"operations\":[{{\
         \"do\":\"set_dashboard\",\"description\":\"D\"}}],\"stored\":{{\"door\":\"browser\",\
         \"person\":{{\"issuer\":\"https://id.example.test\",\"subject\":\"ana\"}},\
         \"snapshot\":{{\"generation\":0,\"identity\":\"sha256:{snapshot}\"}}}}}}",
        entry.as_str()
    );
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(100_000).unwrap(),
        depth: MaxDepth::new(16).unwrap(),
    };
    let body = StepBody {
        contract: "ceyx.edit".to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: ceyx_contracts::document::read_open_json_object(text.as_bytes(), limits).unwrap(),
    };
    let step = NewStep {
        holding: StepHolding::Change(body),
        record_id: None,
        claim: None,
    };
    let sequence = SequenceName::new(&format!("drafts/{}", entry.as_str())).unwrap();
    world.writer.write(&sequence, None, step).await.unwrap();
}
