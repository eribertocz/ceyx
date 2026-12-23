//! A session whose issuer is no longer configured ends at its next use (REL-5.6).

use ceyx_contracts::error::ErrorCode;
use ceyx_storage::session::HeldSessions;

use super::{ISSUER, Setup, cookie_of, with_cookie};
use crate::session::{ConfiguredIssuers, Sessions};

#[tokio::test]
async fn rel_5_6_test_case_27_a_session_of_an_issuer_that_left_ends_for_good_at_its_next_use() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let head = with_cookie(&cookie_of(&created), "auto");
    let others = ConfiguredIssuers::new([format!("{ISSUER}/"), "https://other.example".to_owned()]);
    let without = Sessions {
        issuers: &others,
        ..setup.sessions()
    };
    let refused = without.of_request(&mut feed, &mut memory, &head).await;
    assert_eq!(
        refused.unwrap_err().code_text(),
        ErrorCode::SIGN_SESSION_ENDED.as_str()
    );
    let sequence = created.session.sequence().unwrap();
    assert_eq!(setup.index.entry(&sequence).unwrap(), None);
    let back = setup
        .sessions()
        .of_request(&mut feed, &mut HeldSessions::new(), &head)
        .await;
    assert_eq!(
        back.unwrap_err().code_text(),
        ErrorCode::SIGN_SESSION_ENDED.as_str(),
        "the issuer back in the configuration opens it no more"
    );
}

#[test]
fn rel_5_6_sgn_1_4_an_issuer_is_configured_by_its_exact_text() {
    let issuers = ConfiguredIssuers::new([ISSUER.to_owned()]);
    assert!(issuers.holds(ISSUER));
    for other in [format!("{ISSUER}/"), ISSUER.to_uppercase(), String::new()] {
        assert!(!issuers.holds(&other), "{other}");
    }
}
