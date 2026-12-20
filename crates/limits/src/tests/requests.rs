//! The requests per sliding 60 seconds (ADM-5.1, ADM-5.2, ADM-5.3, ADM-5.6, ADM-5.7; test cases
//! 15, 41 and 43 of ADM).

use super::{at, servers, wait_of};
use crate::{DeclaredProgram, PersonKey, RequestLimiter, RequestLimits, Requester};

/// The limits of the configuration by default: 300 and 300 (CFG-7.1, CFG-7.2).
const DEFAULTS: RequestLimits = RequestLimits {
    person: 300,
    program: 300,
};

/// An invented person.
fn person() -> Requester {
    Requester::Person(PersonKey::new("https://id.example.com", "ana"))
}

#[test]
fn adm_5_1_adm_5_2_request_301_of_a_person_in_60_seconds_waits() {
    let limiter = RequestLimiter::new(DEFAULTS);
    for _ in 0..300 {
        limiter.count(&person(), at(0), servers(1)).unwrap();
    }
    let refused = limiter.count(&person(), at(0), servers(1)).unwrap_err();
    assert_eq!(wait_of(&refused), 60);
}

#[test]
fn adm_5_6_adm_5_7_the_301st_at_59_9_seconds_waits_1_second() {
    let limiter = RequestLimiter::new(DEFAULTS);
    for request in 0..300 {
        limiter
            .count(&person(), at(request * 200), servers(1))
            .unwrap();
    }
    let refused = limiter
        .count(&person(), at(59_900), servers(1))
        .unwrap_err();
    assert_eq!(wait_of(&refused), 1);
}

#[test]
fn adm_5_6_a_request_refused_by_the_limit_is_not_counted() {
    let limiter = RequestLimiter::new(DEFAULTS);
    for _ in 0..300 {
        limiter.count(&person(), at(0), servers(1)).unwrap();
    }
    for _ in 0..50 {
        limiter
            .count(&person(), at(30_000), servers(1))
            .unwrap_err();
    }
    for _ in 0..300 {
        limiter.count(&person(), at(60_000), servers(1)).unwrap();
    }
    let refused = limiter
        .count(&person(), at(60_000), servers(1))
        .unwrap_err();
    assert_eq!(wait_of(&refused), 60);
}

#[test]
fn adm_5_7_the_wait_is_rounded_up_and_at_most_60_seconds() {
    let limiter = RequestLimiter::new(DEFAULTS);
    for _ in 0..300 {
        limiter.count(&person(), at(1_000), servers(1)).unwrap();
    }
    assert_eq!(
        wait_of(&limiter.count(&person(), at(1_000), servers(1)).unwrap_err()),
        60
    );
    assert_eq!(
        wait_of(&limiter.count(&person(), at(1_001), servers(1)).unwrap_err()),
        60
    );
    assert_eq!(
        wait_of(
            &limiter
                .count(&person(), at(31_500), servers(1))
                .unwrap_err()
        ),
        30
    );
    assert_eq!(
        wait_of(
            &limiter
                .count(&person(), at(60_999), servers(1))
                .unwrap_err()
        ),
        1
    );
    limiter.count(&person(), at(61_000), servers(1)).unwrap();
}

#[test]
fn adm_5_3_two_servers_with_a_limit_of_300_accept_at_most_301_in_60_seconds() {
    for limit in [300, 301] {
        let limits = RequestLimits {
            person: limit,
            program: limit,
        };
        let first = RequestLimiter::new(limits);
        let second = RequestLimiter::new(limits);
        let accepted = (0..1_000_u64)
            .filter(|request| {
                let server = if request % 2 == 0 { &first } else { &second };
                server
                    .count(&person(), at(request * 59), servers(2))
                    .is_ok()
            })
            .count();
        assert!(
            accepted <= usize::try_from(limit).unwrap() + 1,
            "{limit}: {accepted}"
        );
        assert!(
            accepted >= usize::try_from(limit).unwrap(),
            "{limit}: {accepted}"
        );
    }
}

#[test]
fn adm_5_3_each_server_counts_its_share_on_its_own() {
    let limiter = RequestLimiter::new(DEFAULTS);
    for _ in 0..43 {
        limiter.count(&person(), at(0), servers(7)).unwrap();
    }
    limiter.count(&person(), at(0), servers(7)).unwrap_err();
    limiter.count(&person(), at(0), servers(1)).unwrap();
}

#[test]
fn adm_5_1_each_person_and_each_declared_program_has_its_own_count() {
    let limits = RequestLimits {
        person: 30,
        program: 40,
    };
    let limiter = RequestLimiter::new(limits);
    let ana = PersonKey::new("https://id.example.com", "ana");
    let program = Requester::Program(ana.clone(), DeclaredProgram::new("reports"));
    let other_program = Requester::Program(ana, DeclaredProgram::new("loader"));
    let other_person = Requester::Person(PersonKey::new("https://id.example.com", "luis"));
    for _ in 0..30 {
        limiter.count(&person(), at(0), servers(1)).unwrap();
        limiter.count(&other_person, at(0), servers(1)).unwrap();
    }
    for _ in 0..40 {
        limiter.count(&program, at(0), servers(1)).unwrap();
        limiter.count(&other_program, at(0), servers(1)).unwrap();
    }
    limiter.count(&person(), at(0), servers(1)).unwrap_err();
    limiter.count(&program, at(0), servers(1)).unwrap_err();
}

#[test]
fn adm_5_3_people_who_stopped_asking_are_forgotten() {
    let limiter = RequestLimiter::new(DEFAULTS);
    for subject in 0..100 {
        let someone = Requester::Person(PersonKey::new(
            "https://id.example.com",
            &subject.to_string(),
        ));
        limiter.count(&someone, at(0), servers(1)).unwrap();
    }
    limiter.count(&person(), at(60_000), servers(1)).unwrap();
    assert_eq!(limiter.requesters(), 1);
    assert_eq!(format!("{:?}", person()), "Person(PersonKey)");
}
