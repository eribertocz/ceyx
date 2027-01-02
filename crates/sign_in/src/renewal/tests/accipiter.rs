//! A renewed token checked with Accipiter, and a renewal that waits for its brake (SGN-5.2, SGN-5.7).

use std::num::NonZeroU32;
use std::sync::Arc;

use ceyx_accipiter_client::BrakeShare;
use ceyx_storage::session::HeldSessions;

use super::fakes::{MemoryStore, ScriptedProvider};
use super::{Installation, SUBJECT, Server, token_answer, user_information};
use crate::accipiter_token::tests::{RESOURCE, Says, Told, claims, token};
use crate::accipiter_token::{TokenAcceptance, TokenCheck};
use crate::attempt::GroupsSource;
use crate::renewal::{Renewal, Renewals};

use super::NOW_SECONDS;

#[tokio::test]
async fn sgn_5_2_sgn_5_7_a_renewed_token_is_checked_and_the_brake_makes_a_renewal_wait() {
    let installation = Installation::new(GroupsSource::IdToken);
    let settings = installation.settings();
    let (store, server) = (MemoryStore::default(), Server::new(1, None));
    let identifier = server.sign_in(&store, &installation).await;
    let access = token(&claims(NOW_SECONDS + 240, NOW_SECONDS + 540));
    let provider = ScriptedProvider::answering(vec![
        Ok(token_answer(None, access.expose(), Some("refresh-1"))),
        Ok(user_information(SUBJECT, r#"["everyone"]"#)),
    ]);
    let accipiter = Arc::new(Told::of([Says::Braked, Says::Yes]));
    let share = || BrakeShare(NonZeroU32::MIN);
    server.wait(240);
    let clock = Arc::new(ceyx_clock_and_randomness::ManualClock::new(
        super::after_sign_in(240),
    ));
    let accipiter_port = Arc::clone(&accipiter) as _;
    let check = TokenCheck::new(accipiter_port, RESOURCE.to_owned(), clock, share);
    let renewals = Renewals {
        accipiter: &check,
        ..server.renewals(&store, &provider, &installation, &settings)
    };
    let mut feed = server.feed(&store).await;
    let mut memory = HeldSessions::new();
    let waits = renewals.renew(&mut feed, &mut memory, &identifier).await;
    assert_eq!(waits, Ok(Renewal::NotDue), "the brake is on");
    accipiter.says.lock().unwrap().pop_front();
    let renewed = renewals.renew(&mut feed, &mut memory, &identifier).await;
    let Ok(Renewal::Renewed(record)) = renewed else {
        panic!("not renewed: {renewed:?}");
    };
    assert_eq!(record.tokens.acceptance, TokenAcceptance::Accepted);
    assert_eq!(*accipiter.sent.lock().unwrap(), [access.expose()]);
    let stored = server.record(&store, &identifier).await.unwrap();
    assert_eq!(stored, record);
}
