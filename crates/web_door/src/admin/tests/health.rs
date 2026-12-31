//! Health (CON-67.5, ADM-3.12, ADM-2.4, ADM-11.3, CFG-1.5, STO-5.7), verifying and downloading
//! the log (CON-67.6, CON-67.7) and the personal folders (CON-67.4, ROL-8.3).

use ceyx_activity_log::record::{Act, Door, Ended, RecordedAct};
use ceyx_activity_log::verify::{Finding, FindingKind};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::{
    ActivityVerificationFirstProblemWhat, ActivityVerificationOutcome, HealthAccipiterState,
    HealthIdentityProviderState, HealthStorageState, Instant, Uuid,
};
use ceyx_storage::act::run_act;
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::tree::{FolderOwner, TreeAct, TreeChange};

use super::super::health::{ServerAlive, configurations_differ, health_document};
use super::super::verify::verification_document;
use super::{ISSUER, Server, administrator, body_of, code_of, kept, members};
use crate::admin::{AccipiterObserved, DamageFound, Observed, ProviderObserved};

/// The instant `text`.
fn instant(text: &str) -> Instant {
    Instant::parse(text).unwrap()
}

/// A server alive of `version` and hash of `digit`.
fn alive(name: &str, version: &str, digit: char) -> ServerAlive {
    ServerAlive {
        name: name.to_owned(),
        version: version.to_owned(),
        configuration: digit.to_string().repeat(64),
        last_sign_of_life: instant("2026-12-18T08:59:58Z"),
    }
}

/// What the server of the tests observes: one server alive.
pub(super) fn observed() -> Observed {
    Observed {
        identity_providers: vec![ProviderObserved {
            id: Identifier::parse("people").unwrap(),
            name: "Invented Company".to_owned(),
            state: HealthIdentityProviderState::Reachable,
            checked_at: instant("2026-12-18T08:59:30Z"),
        }],
        accipiter: None,
        storage: (
            HealthStorageState::Writable,
            instant("2026-12-18T08:59:50Z"),
            0,
        ),
        read_only: false,
        servers: vec![alive("ceyx-a", "0.3.0", 'd')],
        feeds_lag_seconds: 2,
        damage: Vec::new(),
        limits: (600, 1),
    }
}

#[tokio::test]
async fn con_67_5_adm_3_12_sto_5_7_health_holds_what_the_server_observes_and_its_index() {
    let server = Server::new(administrator()).await;
    let body = body_of(&server.ask("GET", "/api/v1/admin/health").await);
    assert!(body.contains("\"contract\":\"ceyx.health\""));
    assert!(body.contains("\"index\":{\"entries\":0,\"memory_bytes\":"));
    assert!(body.contains("\"configurations_differ\":false"));
    assert!(!body.contains("\"damaged\""));
    assert_eq!(members(&body, "name"), ["Invented Company", "ceyx-a"]);
}

#[test]
fn con_67_5_adm_4_3_case_9a_health_says_the_state_the_version_and_the_matrix_of_accipiter() {
    let document = health_document(observed(), (0, 0), None).unwrap();
    assert_eq!(document.accipiter, None);
    let mut seen = observed();
    seen.accipiter = Some(AccipiterObserved {
        state: HealthAccipiterState::Reachable,
        checked_at: instant("2026-12-18T08:59:58Z"),
        version: "9.9.9".to_owned(),
        supported: false,
    });
    let accipiter = health_document(seen, (0, 0), None).unwrap().accipiter;
    let accipiter = accipiter.unwrap();
    assert_eq!(accipiter.state.as_str(), "reachable");
    assert_eq!(accipiter.version, "9.9.9");
    assert!(!accipiter.supported);
}

#[test]
fn con_67_5_adm_2_4_case_9_two_servers_of_one_version_with_two_hashes_differ() {
    let mut seen = observed();
    seen.servers = vec![alive("ceyx-b", "0.3.0", 'e'), alive("ceyx-a", "0.3.0", 'd')];
    let document = health_document(seen, (3, 1_024), Some(2)).unwrap();
    assert!(document.configurations_differ);
    let names: Vec<&str> = document
        .servers
        .iter()
        .map(|server| server.name.as_str())
        .collect();
    assert_eq!(names, ["ceyx-a", "ceyx-b"]);
    assert_eq!(
        document
            .damaged
            .map(ceyx_contracts::document::SafeInteger::get),
        Some(2)
    );
}

#[test]
fn rel_5_8_con_67_5_each_identity_provider_is_listed_in_order_and_the_first_stays_by_itself() {
    let mut seen = observed();
    seen.identity_providers.push(ProviderObserved {
        id: Identifier::parse("partner").unwrap(),
        name: "Invented Partner".to_owned(),
        state: HealthIdentityProviderState::Unreachable,
        checked_at: instant("2026-12-18T08:59:31Z"),
    });
    let document = health_document(seen, (0, 0), None).unwrap();
    assert_eq!(
        document.identity_provider.state,
        HealthIdentityProviderState::Reachable
    );
    let listed: Vec<(String, String, &str, String)> = document
        .identity_providers
        .unwrap()
        .into_iter()
        .map(|provider| {
            (
                provider.id.as_str().to_owned(),
                provider.name,
                provider.state.as_str(),
                provider.checked_at.as_str().to_owned(),
            )
        })
        .collect();
    let item = |id: &str, name: &str, state, at: &str| {
        (id.to_owned(), name.to_owned(), state, at.to_owned())
    };
    assert_eq!(
        listed,
        [
            item(
                "people",
                "Invented Company",
                "reachable",
                "2026-12-18T08:59:30Z"
            ),
            item(
                "partner",
                "Invented Partner",
                "unreachable",
                "2026-12-18T08:59:31Z"
            ),
        ]
    );
}

#[test]
fn adm_11_3_cfg_1_5_two_versions_during_an_upgrade_differ_without_a_fault() {
    let servers = [alive("old", "0.2.0", 'a'), alive("new", "0.3.0", 'b')];
    assert!(!configurations_differ(&servers));
    let document = health_document(
        Observed {
            servers: servers.to_vec(),
            ..observed()
        },
        (0, 0),
        None,
    )
    .unwrap();
    let versions: Vec<&str> = document
        .servers
        .iter()
        .map(|server| server.version.as_str())
        .collect();
    assert_eq!(versions, ["0.3.0", "0.2.0"]);
    assert!(!document.configurations_differ);
}

#[test]
fn con_67_5_damage_is_listed_newest_first_at_most_100() {
    let mut seen = observed();
    seen.damage = (0..105)
        .map(|second| DamageFound {
            found_at: instant(&format!(
                "2026-12-18T08:{:02}:{:02}Z",
                second / 60,
                second % 60
            )),
            sequence: "entries/e_a".to_owned(),
            finding: "CYX_STO_CORRUPT".to_owned(),
        })
        .collect();
    let document = health_document(seen, (0, 0), None).unwrap();
    assert_eq!(document.damage.len(), 100);
    assert_eq!(document.damage[0].found_at.as_str(), "2026-12-18T08:01:44Z");
}

#[test]
fn con_67_6_case_10_a_whole_range_and_an_altered_record_with_its_record_id() {
    let whole = verification_document(7, None).unwrap();
    assert_eq!(whole.outcome, ActivityVerificationOutcome::Whole);
    assert_eq!(whole.days.get(), 7);
    assert!(whole.first_problem.is_none());
    let server = Uuid::parse("01938f2a-0000-7000-8000-000000000002").unwrap();
    let record = Uuid::parse("01938a4e-7c00-7a10-8b20-3c4d5e6f7a8b").unwrap();
    let finding = Finding {
        day: "2026-12-15".to_owned(),
        server: Some(server.clone()),
        kind: FindingKind::BrokenPrevious,
        record_id: Some(record.clone()),
    };
    let broken = verification_document(7, Some(&finding)).unwrap();
    assert_eq!(broken.outcome, ActivityVerificationOutcome::Broken);
    let problem = broken.first_problem.unwrap();
    assert_eq!(
        problem.what,
        ActivityVerificationFirstProblemWhat::AlteredRecord
    );
    assert_eq!(problem.record_id, Some(record));
    assert_eq!(
        problem.chain,
        format!("activity/2026-12-15/{}", server.as_str())
    );
    let missing = Finding {
        day: "2026-12-16".to_owned(),
        server: None,
        kind: FindingKind::MissingDay,
        record_id: None,
    };
    let problem = verification_document(7, Some(&missing))
        .unwrap()
        .first_problem
        .unwrap();
    assert_eq!(
        problem.what,
        ActivityVerificationFirstProblemWhat::MissingDay
    );
    assert_eq!(problem.chain, "activity/digests");
}

#[tokio::test]
async fn con_67_6_con_67_7_case_11_a_range_of_32_days_or_backwards_is_invalid_at_to() {
    let server = Server::new(administrator()).await;
    for (method, route) in [("POST", "verify"), ("GET", "download")] {
        for range in [
            "from=2026-12-01&to=2027-01-01",
            "from=2026-12-07&to=2026-12-06",
        ] {
            let target = format!("/api/v1/admin/activity/{route}?{range}");
            let reply = server.ask(method, &target).await;
            assert_eq!(
                code_of(&reply).as_deref(),
                Some("CYX_HTTP_PARAMETER_INVALID"),
                "{target}"
            );
            assert!(format!("{reply:?}").contains("\"/to\""), "{target}");
        }
    }
    let empty = body_of(
        &server
            .ask(
                "POST",
                "/api/v1/admin/activity/verify?from=2026-12-01&to=2026-12-07",
            )
            .await,
    );
    assert!(empty.contains("\"outcome\":\"broken\""));
    assert!(empty.contains("\"days\":7"));
}

#[tokio::test]
async fn con_67_7_case_12_a_download_streams_the_records_oldest_first_and_records_nothing() {
    let server = Server::new(administrator()).await;
    for _ in 0..30 {
        let act = Act::of_person(
            RecordedAct::SignIn,
            ISSUER,
            "ana",
            Door::Browser,
            uuid::Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0008),
        )
        .unwrap();
        server.recorder.ended(&act, Ended::Done).await.unwrap();
    }
    let before = server.recorded().await.len();
    let target = "/api/v1/admin/activity/download?from=2026-12-17&to=2026-12-19";
    let reply = server.ask("GET", target).await;
    for _ in 0..64 {
        tokio::task::yield_now().await;
    }
    let text = format!("{reply:?}");
    drop(reply);
    for _ in 0..64 {
        tokio::task::yield_now().await;
    }
    assert!(text.contains("application/x-ndjson"));
    assert!(text.contains("ceyx-activity-2026-12-17-2026-12-19.ndjson"));
    assert_eq!(server.recorded().await.len(), before);
    let unknown = server
        .ask("GET", "/api/v1/admin/activity/download?day=1")
        .await;
    assert_eq!(
        code_of(&unknown).as_deref(),
        Some("CYX_HTTP_PARAMETER_INVALID")
    );
}

#[test]
fn con_67_7_the_day_after_ends_months_years_and_leap_februaries() {
    use super::super::download::following_day;
    for (day, next) in [
        ("2026-12-18", "2026-12-19"),
        ("2026-12-31", "2027-01-01"),
        ("2026-04-30", "2026-05-01"),
        ("2026-02-28", "2026-03-01"),
        ("2028-02-28", "2028-02-29"),
        ("2100-02-28", "2100-03-01"),
        ("2000-02-28", "2000-02-29"),
    ] {
        assert_eq!(following_day(day).as_deref(), Some(next), "{day}");
    }
    assert_eq!(following_day("2026-1"), None);
}

#[tokio::test]
async fn con_67_4_rol_8_3_case_8_unused_personal_folders_first_oldest_first() {
    let server = Server::new(administrator()).await;
    for (subject, days) in [("p10", 10_i64), ("p200", 200), ("p100", 100)] {
        server.person(subject, Some(subject), "2026-12-17").await;
        personal_folder(&server, subject, days).await;
    }
    let body = body_of(&server.ask("GET", "/api/v1/admin/personal_folders").await);
    assert_eq!(members(&body, "name"), ["p200", "p100", "p10"]);
    assert_eq!(body.matches("\"unused\":true").count(), 2);
    assert_eq!(body.matches("\"unused\":false").count(), 1);
}

/// Creates the personal folder of `subject`, last used `days` days before 2026-12-18.
pub(super) async fn personal_folder(server: &Server, subject: &str, days: i64) {
    let owner = FolderOwner {
        issuer: ISSUER.to_owned(),
        subject: subject.to_owned(),
    };
    let start = ceyx_clock_and_randomness::WallTime::from_unix_nanoseconds(
        super::START_NANOSECONDS - i128::from(days) * 86_400_000_000_000,
    );
    let day = ceyx_library::folder::day_of(start).unwrap();
    let id = ceyx_library::folder::personal_folder_id(&owner).unwrap();
    let folder = ceyx_library::folder::new_personal_folder(id, &owner, subject.to_owned(), day);
    let act = TreeAct {
        changes: vec![TreeChange::Create(folder)],
        forms: server.forms,
        condemned: kept(super::NoneCondemned),
        levels: 8,
    };
    let sequence = SequenceName::new("folders").unwrap();
    run_act(server.writer, &sequence, &act, kept(Unrecorded))
        .await
        .unwrap();
}

/// A witness that records nothing.
struct Unrecorded;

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
