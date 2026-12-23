//! `ceyx activity verify` (ADM-7.15), on a log written by the Activity log in a local folder:
//! one server records sign-ins each day and closes its chain, another closes the day.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ceyx_activity_log::day::{close_day, close_open_chains, join_day};
use ceyx_activity_log::record::{Act, Door, Ended, RecordedAct, Recorder};
use ceyx_clock_and_randomness::{Clock, ManualClock, Randomness, WallTime};
use ceyx_configuration::{Registry, read, read_secrets};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid;
use ceyx_crypto::{SigningKey, SystemRandomness};
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{ContentName, StepWriter};
use ceyx_storage::store::{FolderUse, LocalFolder, ObjectName, ObjectStore};
use ceyx_telemetry::Metrics;

use super::clean::StopsAnswering;
use super::store_cases::{block, step_object};
use super::version_0_4_0::{SIGNING_KEY, configuration_0_4_0, run_0_4_0};
use super::{Outcome, store_folder};
use crate::ExitStatus;
use crate::activity::print_steps;
use crate::arguments::AskedDays;
use crate::lines::Lines;

/// The server that writes the chains.
const SERVER: &str = "01938f2a-0000-7000-8000-000000000001";

/// The server that closes the days.
const CLOSER: &str = "01938f2a-0000-7000-8000-000000000002";

/// 2026-12-01T10:00:00Z, in nanoseconds since 1970: the first day of the log.
pub(super) const FIRST_DAY: i128 = 1_796_119_200_000_000_000;

/// Another invented Ed25519 key.
const OTHER_KEY: &str = "-----BEGIN PRIVATE KEY-----\n\
                         MC4CAQAwBQYDK2VwBCIEICECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8g\n\
                         -----END PRIVATE KEY-----\n";

/// The lines before the steps of the log.
const OPENED: &str = "ok configuration\nok secrets\nok storage.folder\nok storage.layout\n";

/// The lines of a log that is whole.
const WHOLE: &str = "ok activity.days\nok activity.chains\nok activity.signatures\npassed\n";

/// Nothing is condemned.
struct NothingCondemned;

impl CondemnedContent for NothingCondemned {
    fn is_condemned(&self, _: &ContentName) -> Result<bool, Failure> {
        Ok(false)
    }
}

/// The signing key of `pem`.
fn signing_key(pem: &str) -> SigningKey {
    SigningKey::from_pkcs8(&crate::pem::private_key_document(pem.as_bytes()).unwrap()).unwrap()
}

/// A log in a local folder.
pub(super) struct Log {
    /// The folder.
    pub(super) folder: PathBuf,
    /// The store.
    pub(super) store: LocalFolder,
    /// The configuration that names it.
    pub(super) configuration: PathBuf,
}

impl Log {
    /// The log of `days` days from 2026-12-01, each a chain of 3 sign-ins in a step each,
    /// closed, joined and signed; the last one with the key `last_key`.
    pub(super) fn of_days(name: &str, days: u32, last_key: &str) -> Self {
        let folder = store_folder(name);
        let store =
            LocalFolder::open(&folder, Arc::new(SystemRandomness), FolderUse::Command).unwrap();
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(FIRST_DAY));
        block(async {
            let recorder = Recorder::new(writer(&store, &clock, SERVER), Metrics::disabled());
            for day in 1..=days {
                for _ in 0..3 {
                    recorder.ended(&sign_in(), Ended::Done).await.unwrap();
                }
                recorder.close().await.unwrap();
                clock.advance(Duration::from_hours(24));
                let key = if day == days { last_key } else { SIGNING_KEY };
                close(&store, &clock, &day_text(day), &signing_key(key)).await;
            }
        });
        Self {
            configuration: configuration_0_4_0(name, &folder, ""),
            folder,
            store,
        }
    }

    /// Runs `ceyx activity verify` with `more`, on 2026-12-20.
    fn verify(&self, more: &[&str]) -> Outcome {
        self.verify_on(20, more)
    }

    /// Runs `ceyx activity verify` with `more`, on the day `day` after 2026-11-30.
    fn verify_on(&self, day: u32, more: &[&str]) -> Outcome {
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(FIRST_DAY));
        clock.advance(Duration::from_hours(24 * u64::from(day - 1)));
        run_on(&self.configuration, clock, more)
    }

    /// Every name of the store with its bytes.
    fn contents(&self) -> BTreeMap<String, Vec<u8>> {
        block(self.store.list(""))
            .unwrap()
            .iter()
            .map(|name| {
                let bytes = std::fs::read(self.folder.join(name.as_str())).unwrap();
                (name.as_str().to_owned(), bytes)
            })
            .collect()
    }

    /// Deletes the object `name`.
    fn remove(&self, name: &str) {
        block(self.store.delete(&ObjectName::new(name).unwrap())).unwrap();
    }

    /// Changes one byte of the object `name`.
    fn alter(&self, name: &str) {
        let path = self.folder.join(name);
        let mut bytes = std::fs::read(&path).unwrap();
        bytes[40] ^= 0x01;
        std::fs::write(&path, bytes).unwrap();
    }
}

/// Runs `ceyx activity verify --config <configuration>` with `more`, at the time of `clock`.
fn run_on(configuration: &Path, clock: ManualClock, more: &[&str]) -> Outcome {
    run_0_4_0(
        &["activity", "verify"],
        configuration,
        Arc::new(clock),
        more,
    )
}

/// The writer of the server `server` on `store`.
fn writer<'a>(store: &'a LocalFolder, clock: &'a ManualClock, server: &str) -> StepWriter<'a> {
    StepWriter {
        store,
        clock,
        randomness: &SystemRandomness as &dyn Randomness,
        server: Uuid::parse(server).unwrap(),
    }
}

/// Closes `day` as another server, its digest signed with `key`.
async fn close(store: &LocalFolder, clock: &ManualClock, day: &str, key: &SigningKey) {
    let steps = writer(store, clock, CLOSER);
    let chains = close_open_chains(&steps, day).await.unwrap();
    join_day(&steps, day, &NothingCondemned).await.unwrap();
    close_day(&steps, day, &chains, key).await.unwrap();
}

/// A sign-in of an invented person.
fn sign_in() -> Act {
    let request = uuid::Uuid::from_u128(0x0193_8f2a_5b6c_7d8e_9f01_2345_6789_abcd);
    Act::of_person(
        RecordedAct::SignIn,
        "https://id.example.test",
        "ana",
        Door::Browser,
        request,
    )
    .unwrap()
}

/// The day `day` of the log, `2026-12-<day>`.
fn day_text(day: u32) -> String {
    format!("2026-12-{day:02}")
}

/// The object of step `number` of the chain of the day `day`.
fn chain_object(day: u32, number: u64) -> String {
    step_object(&format!("activity/{}/{SERVER}", day_text(day)), number)
}

/// The object of step `number` of the digests.
fn digest_object(number: u64) -> String {
    step_object("activity/digests", number)
}

/// The line of the problem of `step` that names `object`.
fn broken(step: &str, object: &str) -> String {
    format!("FAIL {step} CYX_ACT_CHAIN_BROKEN {object}\n")
}

/// The lines of a log whose chains are broken at `objects`.
fn chains_broken(objects: &[String]) -> String {
    let lines: String = objects
        .iter()
        .map(|object| broken("activity.chains", object))
        .collect();
    format!("{OPENED}ok activity.days\n{lines}skip activity.signatures\nfailed\n")
}

#[test]
fn adm_7_15_test_case_20_a_whole_log_of_3_days_passes_and_nothing_is_written() {
    let log = Log::of_days("activity-whole", 3, SIGNING_KEY);
    let before = log.contents();
    let outcome = log.verify(&[]);
    assert_eq!(outcome.output, format!("{OPENED}{WHOLE}"));
    assert_eq!(outcome.status, ExitStatus::Passed);
    assert_eq!(outcome.status.code(), 0);
    assert_eq!(log.contents(), before);
}

#[test]
fn adm_7_15_con_15_11_test_case_21_the_last_3_records_of_a_chain_deleted_name_the_object() {
    let log = Log::of_days("activity-shortened", 3, SIGNING_KEY);
    let steps: Vec<String> = log
        .contents()
        .into_keys()
        .filter(|name| name.starts_with(&format!("activity/2026-12-02/{SERVER}/")))
        .collect();
    let kept = steps.len() - 3;
    for name in &steps[kept..] {
        log.remove(name);
    }
    let outcome = log.verify(&[]);
    assert_eq!(outcome.output, chains_broken(&[steps[kept].clone()]));
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(outcome.status.code(), 1);
}

#[test]
fn adm_7_15_test_case_22_a_digest_removed_names_the_step_expected() {
    let log = Log::of_days("activity-digest-removed", 4, SIGNING_KEY);
    log.remove(&digest_object(2));
    let days =
        broken("activity.days", &digest_object(2)) + &broken("activity.days", &digest_object(3));
    let expected =
        format!("{OPENED}{days}skip activity.chains\nskip activity.signatures\nfailed\n");
    assert_eq!(log.verify(&[]).output, expected);
}

#[test]
fn adm_7_15_the_first_and_the_last_digests_removed_show_too() {
    for removed in [1, 3] {
        let log = Log::of_days("activity-digest-end", 3, SIGNING_KEY);
        log.remove(&digest_object(removed));
        let output = log.verify(&[]).output;
        let named = broken("activity.days", &digest_object(removed));
        assert!(output.contains(&named), "{output}");
        assert!(output.ends_with("skip activity.signatures\nfailed\n"));
    }
}

#[test]
fn adm_7_15_test_case_22_a_signature_that_does_not_verify_names_the_step_of_its_digest() {
    let log = Log::of_days("activity-signature", 3, OTHER_KEY);
    let outcome = log.verify(&[]);
    let named = broken("activity.signatures", &digest_object(3));
    assert_eq!(
        outcome.output,
        format!("{OPENED}ok activity.days\nok activity.chains\n{named}failed\n")
    );
    let earlier = log.verify(&["--to", "2026-12-02"]);
    assert_eq!(earlier.output, format!("{OPENED}{WHOLE}"));
}

#[test]
fn adm_7_15_only_the_days_asked_are_verified_and_a_day_not_closed_is_left_out() {
    let log = Log::of_days("activity-range", 3, SIGNING_KEY);
    log.remove(&chain_object(1, 2));
    let broken = chains_broken(&[chain_object(1, 2)]);
    assert_eq!(log.verify(&[]).output, broken);
    assert_eq!(log.verify(&["--to", "2026-12-01"]).output, broken);
    assert_eq!(log.verify(&["--from", "2026-11-01"]).output, broken);
    let whole = format!("{OPENED}{WHOLE}");
    for days in [
        &["--from", "2026-12-02"][..],
        &["--from", "2026-12-02", "--to", "2026-12-19"],
        &["--from", "2026-12-10"],
    ] {
        assert_eq!(log.verify(days).output, whole, "{days:?}");
    }
}

#[test]
fn adm_7_15_con_15_3_every_damaged_object_is_the_one_that_does_not_follow() {
    let log = Log::of_days("activity-damaged", 3, SIGNING_KEY);
    log.alter(&chain_object(1, 3));
    log.alter(&chain_object(3, 1));
    let expected = chains_broken(&[chain_object(1, 3), chain_object(3, 1)]);
    assert_eq!(log.verify(&[]).output, expected);
    log.alter(&digest_object(1));
    let output = log.verify(&[]).output;
    assert!(output.contains(&broken("activity.days", &digest_object(1))));
}

#[test]
fn adm_7_15_sto_8_6_test_case_26_a_record_after_chain_closed_names_its_object() {
    let log = Log::of_days("activity-after-closed", 1, SIGNING_KEY);
    let chain = format!("activity/2026-12-01/{SERVER}");
    let steps = log
        .contents()
        .into_keys()
        .filter(|name| name.starts_with(&format!("{chain}/")))
        .count();
    let written = step_object(&chain, u64::try_from(steps).unwrap() + 2);
    let bytes = std::fs::read(log.folder.join(chain_object(1, 1))).unwrap();
    std::fs::write(log.folder.join(&written), bytes).unwrap();
    assert_eq!(log.verify(&[]).output, chains_broken(&[written]));
}

#[test]
fn adm_7_15_sto_8_5_a_day_past_its_keeping_time_is_verified_by_its_digest_alone() {
    let log = Log::of_days("activity-removed", 2, SIGNING_KEY);
    for name in log.contents().into_keys() {
        if name.starts_with("activity/2026-12-01/") {
            log.remove(&name);
        }
    }
    log.alter(&chain_object(2, 1));
    let missing = chains_broken(&[chain_object(1, 1), chain_object(2, 1)]);
    assert_eq!(log.verify(&[]).output, missing);
    assert_eq!(log.verify_on(401, &[]).output, missing);
    let second = chains_broken(&[chain_object(2, 1)]);
    assert_eq!(log.verify_on(402, &[]).output, second);
    let whole = format!("{OPENED}{WHOLE}");
    assert_eq!(log.verify_on(403, &[]).output, whole);
}

#[test]
fn adm_7_15_an_empty_store_has_no_day_to_verify() {
    let log = Log::of_days("activity-empty", 0, SIGNING_KEY);
    assert_eq!(log.verify(&[]).output, format!("{OPENED}{WHOLE}"));
}

#[test]
fn adm_7_5_test_case_23_a_day_that_is_no_date_and_to_before_from_are_refused() {
    for days in [
        &["--from", "2026-02-30"][..],
        &["--to", "yesterday"],
        &["--from", "2026-12-10", "--to", "2026-12-01"],
        &["--from"],
        &["--from", "2026-12-01", "--from", "2026-12-01"],
    ] {
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(FIRST_DAY));
        assert!(clock.wall_time().rfc3339().is_some());
        let outcome = run_on(Path::new("not-read.toml"), clock, days);
        assert_eq!(
            outcome.output, "FAIL arguments CYX_ADM_ARGUMENTS_INVALID\nnot run\n",
            "{days:?}"
        );
        assert_eq!(outcome.status, ExitStatus::CouldNotRun);
    }
}

#[test]
fn adm_7_15_a_newer_layout_skips_every_step_of_the_log() {
    let log = Log::of_days("activity-newer", 0, SIGNING_KEY);
    super::store_cases::TestStore::open(&log.folder, 0).layout(2);
    assert_eq!(
        log.verify(&[]).output,
        "ok configuration\nok secrets\nok storage.folder\n\
         FAIL storage.layout CYX_STO_LAYOUT_NEWER\nskip activity.days\nskip activity.chains\n\
         skip activity.signatures\nfailed\n"
    );
}

#[test]
fn adm_7_15_nothing_is_verified_without_a_configuration() {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(FIRST_DAY));
    let outcome = run_on(Path::new("not-read.toml"), clock, &[]);
    assert_eq!(
        outcome.status,
        ExitStatus::CouldNotRun,
        "{}",
        outcome.output
    );
}

#[test]
fn adm_7_15_a_store_that_stops_answering_at_any_request_fails_the_first_step() {
    let log = Log::of_days("activity-stops", 2, SIGNING_KEY);
    let text = std::fs::read_to_string(&log.configuration).unwrap();
    let configuration = read(&text, &Registry::installation_0_4_0()).unwrap();
    let mut source = super::serve::secrets();
    source
        .variables
        .insert("SIGNING_KEY".to_owned(), SIGNING_KEY.to_owned());
    let secrets = read_secrets(&configuration, &source).unwrap();
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(FIRST_DAY));
    clock.advance(Duration::from_hours(24 * 5));
    let verified = |answered| {
        let store = StopsAnswering::after(&log.store, answered);
        let asked = AskedDays {
            from: None,
            to: None,
        };
        block(crate::activity::verified(
            &store,
            &configuration,
            &secrets,
            &clock,
            asked,
        ))
    };
    let mut failed = 0;
    while let Err(failure) = verified(failed) {
        assert_eq!(failure, Failure::internal(), "after {failed}");
        failed += 1;
    }
    assert!(failed > 10, "{failed} requests");
    let mut output = Vec::new();
    let mut lines = Lines::new(&mut output);
    assert_eq!(print_steps(verified(0), &mut lines), Ok(false));
    assert_eq!(
        String::from_utf8(output).unwrap(),
        "FAIL activity.days CYX_INTERNAL\nskip activity.chains\nskip activity.signatures\n"
    );
}
