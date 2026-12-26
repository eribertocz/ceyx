//! Several issuer entries on the routes of sign-in (REL-5.1, REL-5.3 to REL-5.5): the entry a start
//! names, the return address of each, and the groups of one with a prefix.

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::Reply;
use ceyx_sign_in::attempt::ReturnAddress;

use super::{
    AUTHORIZATION, ID_TOKEN, STATE, Server, attempt_cleared, attempt_cookie, failure_page_of,
    first_entry, get, page_to, valid_return,
};
use crate::sign_in::SignInEntry;

/// The issuer of the other entry, whose provider answers nothing.
const OTHER_ISSUER: &str = "https://partner.example.com";

/// The first entry as one after another: the entry `id`, with its own return address.
fn entry_after(id: &str) -> SignInEntry {
    let mut entry = first_entry();
    entry.attempts.entry = Identifier::parse(id).unwrap();
    entry.attempts.return_address =
        ReturnAddress::of_entry("https://ceyx.example.com", &entry.attempts.entry);
    entry
}

/// The entry `id` of another issuer, first.
fn other_entry(id: &str) -> SignInEntry {
    let mut entry = first_entry();
    entry.attempts.entry = Identifier::parse(id).unwrap();
    entry.identity.issuer = OTHER_ISSUER.to_owned();
    entry
}

/// A server whose first entry is `main`, of a provider that answers nothing, and whose second is
/// `partner`, of the provider that answers.
fn two_issuers() -> Server {
    let mut server = Server::new(ID_TOKEN);
    server.entries = vec![other_entry("main"), entry_after("partner")];
    server
}

/// The provider's valid answer to the first attempt at the return address `path`.
fn return_at(path: &str) -> String {
    valid_return().replace("/signin/return", path)
}

#[tokio::test]
async fn rel_5_1_rel_5_5_the_second_entry_signs_in_at_its_return_address_while_the_first_is_down() {
    let server = two_issuers();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let started = format!(
        "{:?}",
        get(&routes, "/signin?issuer=partner&place=/d", &[]).await
    );
    assert!(
        started.contains(&format!("{AUTHORIZATION}?"))
            && started.contains("signin%2Freturn%2Fpartner"),
        "{started}"
    );
    let down = get(&routes, "/signin?issuer=main", &[]).await;
    assert_eq!(down, failure_page_of("CYX_SIGN_PROVIDER_UNAVAILABLE"));
    let cookie = attempt_cookie();
    let target = return_at("/signin/return/partner");
    let reply = format!("{:?}", get(&routes, &target, &[("Cookie", &cookie)]).await);
    assert!(reply.contains("Set(Session, "), "{reply}");
}

#[tokio::test]
async fn rel_5_4_test_case_24_a_start_that_names_no_entry_of_several_starts_and_stores_nothing() {
    let server = two_issuers();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    for target in [
        "/signin",
        "/signin?place=/d",
        "/signin?issuer=",
        "/signin?issuer=nobody",
        "/signin?issuer=Partner",
        "/signin?issuer=main&issuer=partner",
        "/signin?issuer=%zz",
        "/signin?issuer=https%3A%2F%2Fpartner.example.com",
    ] {
        assert_eq!(
            get(&routes, target, &[]).await,
            page_to("/#signin"),
            "{target}"
        );
    }
    assert!(server.provider.calls().is_empty());
    assert_eq!(server.stored_attempts(), 0);
}

#[tokio::test]
async fn rel_5_4_with_one_entry_the_parameter_issuer_is_never_read() {
    for target in ["/signin?issuer=nobody", "/signin?issuer=a&issuer=b"] {
        let server = Server::new(ID_TOKEN);
        let feed = server.feed().await;
        let routes = server.routes(&feed);
        let reply = format!("{:?}", get(&routes, target, &[]).await);
        assert!(reply.contains("ToIdentityProvider"), "{reply}");
        assert_eq!(server.stored_attempts(), 1);
    }
}

#[tokio::test]
async fn rel_5_5_test_case_25_an_answer_at_the_return_address_of_the_other_entry_is_refused() {
    let server = two_issuers();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, "/signin?issuer=partner", &[]).await;
    let calls = server.provider.calls();
    let cookie = attempt_cookie();
    for path in ["/signin/return", "/signin/return/partner"] {
        let reply = get(&routes, &return_at(path), &[("Cookie", &cookie)]).await;
        let refused = failure_page_of("CYX_SIGN_FAILED").with_cookie(attempt_cleared());
        assert_eq!(reply, refused, "{path}: the attempt is used, and refused");
    }
    assert_eq!(server.provider.calls(), calls, "no provider is asked");
    assert_eq!(server.refusals.count(), 2);
}

#[tokio::test]
async fn rel_5_5_the_return_address_of_no_entry_or_of_the_first_by_its_id_is_an_unknown_path() {
    let unknown = Reply::failure(Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND));
    let cookie = attempt_cookie();
    let one = Server::new(ID_TOKEN);
    let several = two_issuers();
    for (server, ids) in [
        (&one, ["people", "partner"]),
        (&several, ["main", "nobody"]),
    ] {
        let feed = server.feed().await;
        let routes = server.routes(&feed);
        for id in ids {
            let target = format!("/signin/return/{id}?state={STATE}&issuer=partner");
            let reply = get(&routes, &target, &[("Cookie", &cookie)]).await;
            assert_eq!(reply, unknown, "{id}");
        }
        assert_eq!(server.refusals.count(), 0);
    }
}

#[tokio::test]
async fn rel_5_3_test_case_23_a_group_of_an_entry_with_a_prefix_gives_no_role_by_its_own_name() {
    let mut server = Server::new(ID_TOKEN);
    server.entries[0].identity.group_prefix = "partner/".to_owned();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, "/signin", &[]).await;
    let cookie = attempt_cookie();
    let reply = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;
    let refused = failure_page_of("CYX_SIGN_NO_ROLE").with_cookie(attempt_cleared());
    assert_eq!(reply, refused, "partner/bi-authors is not bi-authors");
}

#[tokio::test]
async fn rel_4_9_adm_6_11_adm_6_4_the_sign_ins_of_every_entry_are_counted_together_by_outcome_alone()
 {
    let server = two_issuers();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let cookie = attempt_cookie();
    // One started at `partner`, one whose provider is down, one sent back to choose.
    for target in [
        "/signin?issuer=partner",
        "/signin?issuer=main",
        "/signin?issuer=nobody",
    ] {
        let _ = get(&routes, target, &[]).await;
    }
    let target = return_at("/signin/return/partner");
    let _ = get(&routes, &target, &[("Cookie", &cookie)]).await;
    // A return address of no entry is an unknown path, not a sign-in.
    let unknown = return_at("/signin/return/nobody");
    let _ = get(&routes, &unknown, &[("Cookie", &cookie)]).await;
    assert_eq!(*server.refusals.1.lock().unwrap(), ["unavailable", "ok"]);
}
