//! The page of SGN-3.18 and CON-43.4 (CON-45.3): its status, type, policy, cache and body.

use super::super::page::{failure_page, navigation_page};
use super::{REQUEST_ID, Server, attempt_cleared, failure_page_of, get, page, page_to};
use ceyx_contracts::error::{ErrorCode, Failure};

#[test]
fn con_45_3_the_page_is_200_html_of_the_application_policy_not_stored_with_one_meta_refresh() {
    let expected = page("<!doctype html><meta http-equiv=\"refresh\" content=\"0;url=/d/sales\">");

    assert_eq!(navigation_page("/d/sales"), expected);
}

#[test]
fn con_45_3_the_address_is_written_as_an_attribute_value() {
    let reply = navigation_page("/d/a&b?\"x\"<y>'z'");

    assert_eq!(
        reply,
        page_to("/d/a&amp;b?&quot;x&quot;&lt;y&gt;&#39;z&#39;")
    );
}

#[test]
fn con_43_4_a_failure_navigates_to_the_screen_with_its_code_and_the_request() {
    let reply = failure_page(Failure::new(ErrorCode::SIGN_NO_ROLE), REQUEST_ID);

    assert_eq!(reply, failure_page_of("CYX_SIGN_NO_ROLE"));
}

#[tokio::test]
async fn con_43_4_a_return_with_an_unknown_state_answers_the_page_of_cyx_sign_failed_with_no_script()
 {
    let server = Server::new(super::ID_TOKEN);
    let feed = server.feed().await;
    let routes = server.routes(&feed);

    let reply = get(
        &routes,
        "/signin/return?state=unknown&code=invented-code",
        &[],
    )
    .await;

    assert_eq!(
        reply,
        failure_page_of("CYX_SIGN_FAILED").with_cookie(attempt_cleared())
    );
}
