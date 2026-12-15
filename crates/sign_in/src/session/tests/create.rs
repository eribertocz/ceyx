//! Creating a session: its identifier, what is kept, and its creation in the feed (SGN-1.6,
//! SGN-4.1, SGN-4.2, SGN-4.10; test case 14).

use ceyx_contracts::generated::{SessionsSessionDevice, SessionsSessionKind};
use ceyx_crypto::sha256;
use ceyx_index::session::{SessionPerson, whole_milliseconds};
use ceyx_roles::Role;
use ceyx_storage::feed::{FeedRecord, Outcome, read_feed_step};
use ceyx_storage::sequence::{StepNumber, StepRead, read_step};
use ceyx_storage::session::{HeldSessions, SealedRead, TokenGeneration};

use super::{ISSUER, Setup, access_token, after_now, cookie_of, other_keys};

#[tokio::test]
async fn sgn_4_1_the_identifier_is_256_new_random_bits_at_every_sign_in() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let first = setup.create(&mut feed, &mut memory).await;
    let second = setup.create(&mut feed, &mut memory).await;
    let (first_cookie, second_cookie) = (cookie_of(&first), cookie_of(&second));
    assert_eq!(first_cookie.len(), 64);
    assert_ne!(first_cookie, second_cookie);
    assert_ne!(
        first.session.sequence().unwrap(),
        second.session.sequence().unwrap()
    );
}

#[tokio::test]
async fn sgn_1_6_the_identifier_and_the_instants_come_from_the_ports() {
    let one = Setup::new(4);
    let other = Setup::new(4);
    let mut memory = HeldSessions::new();
    let mut feed = one.feed_on(&one.store).await;
    let first = one.create(&mut feed, &mut memory).await;
    let mut feed = other.feed_on(&other.store).await;
    let again = other.create(&mut feed, &mut memory).await;
    assert_eq!(cookie_of(&first), cookie_of(&again));
    let record = first.session.record();
    assert_eq!(record.entry.started, whole_milliseconds(after_now(0)));
    assert_eq!(record.last_used, record.entry.started);
}

#[tokio::test]
async fn sgn_4_2_the_server_keeps_what_the_session_needs() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let sequence = created.session.sequence().unwrap();
    let read = setup
        .steps_on(&setup.store, &setup.keys)
        .end(&sequence, None)
        .await
        .unwrap();
    let SealedRead::Found(step) = read else {
        panic!("the step opens");
    };
    let record = super::super::SessionRecord::read(step.document().body.as_ref().unwrap()).unwrap();
    assert_eq!(&record, created.session.record());
    let person = SessionPerson::new(ISSUER.to_owned(), "a1b2c3d4-person-0002".to_owned());
    assert_eq!(record.entry.person, person);
    assert_eq!(record.entry.sid.as_deref(), Some("provider-session-1"));
    assert_eq!(record.entry.kind, SessionsSessionKind::Person);
    assert_eq!(record.device, SessionsSessionDevice::Phone);
    assert_eq!(record.role, Role::Author);
    assert_eq!(
        record.groups.iter().collect::<Vec<_>>(),
        ["everyone", "bi-authors"]
    );
    assert_eq!(record.tokens.access_token.expose(), access_token());
    assert!(record.tokens.refresh_token.is_some());
    assert_eq!(
        record.tokens.access_expires,
        Some(whole_milliseconds(after_now(300)))
    );
    assert_eq!(record.tokens.generation, TokenGeneration::FIRST);
}

#[tokio::test]
async fn sgn_4_2_the_sequence_is_named_by_the_digest_and_no_token_is_readable() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let cookie = cookie_of(&created);
    let bits: Vec<u8> = (0..32)
        .map(|index| u8::from_str_radix(&cookie[index * 2..index * 2 + 2], 16).unwrap())
        .collect();
    let digest: String = sha256(&bits)
        .iter()
        .fold(String::new(), |text, byte| text + &format!("{byte:02x}"));
    let sequence = created.session.sequence().unwrap();
    assert_eq!(sequence.as_str(), format!("sessions/{digest}"));
    for (name, bytes) in setup.store.objects() {
        assert!(!name.contains(&cookie), "{name}");
        let token = access_token().as_bytes();
        assert!(!bytes.windows(token.len()).any(|window| window == token));
        assert!(!bytes.windows(10).any(|window| window == b"bi-authors"));
    }
    let other = other_keys();
    let read = setup
        .steps_on(&setup.store, &other)
        .read(&sequence, StepNumber::FIRST)
        .await
        .unwrap();
    assert_eq!(read, SealedRead::NotOpened);
}

#[tokio::test]
async fn sgn_4_10_the_creation_is_announced_then_done_in_the_feed() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let sequence = created.session.sequence().unwrap();
    let feed_sequence =
        ceyx_storage::sequence::SequenceName::new(&format!("feeds/{}", feed.identity().as_str()))
            .unwrap();
    let mut records = Vec::new();
    for number in 1..=2 {
        let StepRead::Found(step) = read_step(
            &setup.store,
            &feed_sequence,
            StepNumber::new(number).unwrap(),
        )
        .await
        .unwrap() else {
            panic!("feed step {number}");
        };
        records.extend(read_feed_step(&step).unwrap());
    }
    let first = StepNumber::FIRST;
    assert_eq!(
        records,
        [
            FeedRecord::Announcement {
                sequence: sequence.clone(),
                number: first
            },
            FeedRecord::Done {
                sequence: sequence.clone(),
                number: first,
                outcome: Outcome::Done
            },
        ]
    );
    let entry = setup.index.entry(&sequence).unwrap().unwrap();
    assert_eq!(&entry, &created.session.record().entry);
}
