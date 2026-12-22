//! Cleaning in its two phases (STO-9.3, STO-9.5, STO-9.7, STO-9.9, STO-9.10) and the list it
//! condemns (CON-56).

use std::collections::BTreeSet;

use ceyx_contracts::generated::{
    Date, PersonContract, PersonDocument, PersonPersonIdentity, PersonPreferences,
};
use ceyx_storage::bundle::{parse_version, read_bundles, read_file, read_files, store_application};
use ceyx_storage::person::{change_person, forget_person, read_person};
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::session::{SealedSteps, SessionKeys};
use ceyx_storage::store::ObjectName;

use super::{NoneCondemned, Server, kept, settings};
use crate::cleaning::condemned::{MOST_CONDEMNED, condemned_bytes, first_condemned, names_of};
use crate::cleaning::{Cleaned, CleaningInputs};
use crate::settings::CleaningBy;

/// The key of `keys.sessions` of the tests, invented.
const SESSION_KEY: &[u8] = b"0f0e0d0c0b0a09080706050403020100f0e0d0c0b0a090807060504030201000";

/// What a cleaning turn of `server` reads, with the versions `alive`.
pub(super) fn inputs(server: &Server, alive: &'static [&'static str]) -> CleaningInputs<'static> {
    let versions: Vec<_> = alive
        .iter()
        .map(|text| parse_version(text).unwrap())
        .collect();
    let sealed = kept(SealedSteps {
        store: server.store,
        keys: kept(SessionKeys::from_configured(&[SESSION_KEY]).unwrap()),
        clock: server.writer.clock,
        randomness: server.writer.randomness,
        server: server.writer.server.clone(),
    });
    CleaningInputs {
        alive: kept(versions),
        sealed,
        forms: kept(ceyx_index::library::TextNameForm::new().unwrap()),
        levels: 8,
    }
}

/// The application of a version: two files.
fn application(tag: &str, shared: &str) -> Vec<(String, Vec<u8>)> {
    vec![
        (
            format!("assets/index-{tag}.js"),
            format!("js {tag}").into_bytes(),
        ),
        ("assets/shared.css".to_owned(), shared.as_bytes().to_vec()),
    ]
}

#[test]
fn con_56_1_con_56_2_case_18_a_turn_condemns_the_first_50_000_names_in_byte_order() {
    let removable: BTreeSet<ObjectName> = (0..=MOST_CONDEMNED)
        .map(|index| ObjectName::new(&format!("content/{index:064x}/0")).unwrap())
        .collect();
    let first = first_condemned(&removable);
    assert_eq!(first.len(), 50_000);
    assert_eq!(first[0].as_str(), format!("content/{:064x}/0", 0));
    assert_eq!(
        first.last().unwrap().as_str(),
        format!("content/{:064x}/0", 49_999)
    );
    let bytes = condemned_bytes(&first[..3]);
    assert_eq!(names_of(&bytes).unwrap(), first[..3]);
    assert!(names_of(&condemned_bytes(&[])).unwrap().is_empty());
}

#[test]
fn con_56_3_a_list_out_of_order_or_with_a_name_twice_is_damaged() {
    let list = |names: &str| {
        format!(
            "{{\"contract\":\"ceyx.condemned\",\"contract_version\":\"1.0.0\",\"names\":[{names}]}}"
        )
    };
    assert!(names_of(list("\"b\",\"a\"").as_bytes()).is_err());
    assert!(names_of(list("\"a\",\"a\"").as_bytes()).is_err());
    assert!(names_of(list("\"a\",\"b\"").as_bytes()).is_ok());
    assert!(names_of(b"{}").is_err());
}

#[tokio::test]
async fn sto_9_9_case_10_with_cleaning_by_command_no_server_takes_the_turn() {
    let server = Server::new().await;
    let mut by_command = settings();
    by_command.cleaning = CleaningBy::Command;
    let turns = server.turns(by_command);
    assert_eq!(
        turns.cleaning_turn(inputs(&server, &[])).await.unwrap(),
        Cleaned::ByCommand
    );
    assert!(server.store.names("work/").is_empty());
    assert!(matches!(
        turns.clean_once(inputs(&server, &[])).await.unwrap(),
        Cleaned::Condemned(_)
    ));
}

#[tokio::test]
async fn sto_9_4_sto_9_10_case_46_a_forgotten_person_goes_at_the_next_turn_without_the_wait() {
    let server = Server::new().await;
    let sequence = SequenceName::new(&format!("people/{}", "ab".repeat(32))).unwrap();
    let on = read_person(server.store, &sequence).await.unwrap();
    let record = PersonDocument {
        contract: PersonContract::CeyxPerson,
        contract_version: "1.0.0".to_owned(),
        email: None,
        favorites: None,
        id: PersonPersonIdentity {
            issuer: "https://id.example.test".to_owned(),
            subject: "ana".to_owned(),
        },
        last_sign_in: Date::parse("2026-12-17").unwrap(),
        name: Some("Ana".to_owned()),
        pinned: None,
        preferences: PersonPreferences {
            default_navigation: None,
            density: None,
            editor: None,
            formats: None,
            high_contrast: None,
            language: None,
            navigation: None,
            patterns: None,
            reduced_motion: None,
            shortcuts: None,
            side_bar: None,
            theme: None,
        },
        recent: None,
    };
    change_person(server.writer, &sequence, &on, &record)
        .await
        .unwrap();
    forget_person(server.writer, &sequence).await.unwrap();
    assert_eq!(server.store.names("people/").len(), 2);
    let turns = server.turns(settings());
    turns.cleaning_turn(inputs(&server, &[])).await.unwrap();
    assert!(server.store.names("people/").is_empty());
}

/// One cleaning turn of `server` with the versions `alive`.
pub(super) async fn turn(server: &Server, alive: &'static [&'static str]) -> Cleaned {
    server
        .turns(settings())
        .cleaning_turn(inputs(server, alive))
        .await
        .unwrap()
}

/// Stores the applications of 0.2.0 and of 0.3.0, the first sharing `shared` with the second's
/// `second`, and gives 0.2.0 `last_seen` through two turns with only 0.3.0 alive.
async fn two_versions(server: &Server, second: &str) {
    for (version, tag, shared) in [("0.2.0", "old", "shared"), ("0.3.0", "new", second)] {
        store_application(
            server.writer,
            &NoneCondemned,
            parse_version(version).unwrap(),
            &application(tag, shared),
        )
        .await
        .unwrap();
    }
    assert_eq!(turn(server, &["0.3.0"]).await, Cleaned::Condemned(0));
    server.advance_hours(24);
    assert_eq!(turn(server, &["0.3.0"]).await, Cleaned::Deleted(0));
}

/// Whether every file of every version `bundles` lists can be read.
async fn every_file_reads(server: &Server) -> bool {
    let held = read_bundles(server.store).await.unwrap();
    for stored in held.versions() {
        let files = read_files(server.store, &stored.version, &stored.files)
            .await
            .unwrap();
        for file in files {
            if read_file(server.store, &file).await.is_err() {
                return false;
            }
        }
    }
    true
}

#[tokio::test]
async fn sto_9_3_sto_9_7_sto_11_7_case_45_a_version_stopped_31_days_ago_goes_in_two_phases() {
    let server = Server::new().await;
    two_versions(&server, "shared").await;
    let seen = read_bundles(server.store).await.unwrap();
    assert!(seen.versions()[0].last_seen.is_some());
    assert!(seen.versions()[1].last_seen.is_none());
    server.advance_hours(31 * 24);
    let Cleaned::Condemned(condemned) = turn(&server, &["0.3.0"]).await else {
        panic!("no condemn turn");
    };
    assert!(condemned >= 2);
    assert_eq!(
        read_bundles(server.store).await.unwrap().versions().len(),
        1
    );
    server.advance_hours(23);
    assert_eq!(turn(&server, &["0.3.0"]).await, Cleaned::NotDue);
    server.advance_hours(2);
    assert_eq!(turn(&server, &["0.3.0"]).await, Cleaned::Deleted(condemned));
    assert!(
        server
            .store
            .names("")
            .iter()
            .all(|name| !name.contains("index-old"))
    );
    assert!(every_file_reads(&server).await);
}

#[tokio::test]
async fn sto_9_7_case_7_what_is_no_longer_removable_at_the_delete_turn_is_spared() {
    let server = Server::new().await;
    two_versions(&server, "other").await;
    server.advance_hours(31 * 24);
    let Cleaned::Condemned(condemned) = turn(&server, &["0.3.0"]).await else {
        panic!("no condemn turn");
    };
    assert!(condemned > 0);
    let old = parse_version("0.2.0").unwrap();
    store_application(
        server.writer,
        &NoneCondemned,
        old,
        &application("old", "shared"),
    )
    .await
    .unwrap();
    server.advance_hours(25);
    let Cleaned::Deleted(deleted) = turn(&server, &["0.3.0", "0.2.0"]).await else {
        panic!("no delete turn");
    };
    assert!(deleted < condemned);
    assert_eq!(
        read_bundles(server.store).await.unwrap().versions().len(),
        2
    );
    assert!(every_file_reads(&server).await);
}

/// A witness that records nothing.
pub(super) struct Unrecorded;

impl ceyx_storage::act::ActWitness for Unrecorded {
    fn announce<'a>(
        &'a self,
        _: &'a ceyx_storage::sequence::StepPlace,
    ) -> ceyx_storage::store::StoreFuture<'a, String> {
        Box::pin(async { Ok("0190a5b2-0000-7000-8000-000000000001".to_owned()) })
    }

    fn done<'a>(
        &'a self,
        _: &'a ceyx_storage::sequence::StepPlace,
        _: ceyx_storage::feed::Outcome,
    ) -> ceyx_storage::store::StoreFuture<'a, ()> {
        Box::pin(async { Ok(()) })
    }
}
