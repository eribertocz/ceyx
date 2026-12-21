//! The published contracts and tokens (CON-27.4; test case 29 of CON) and the key set while a key
//! is replaced (SGN-11.1, SGN-11.2).

use ceyx_contracts::document::{Node, canonical_bytes};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_crypto::SigningKey;
use ceyx_http_server::{Caching, Reply, ReplyBody, Status};

use super::support::{get, plain_door};
use crate::published::KeySet;

/// The version of this release.
const RELEASE: &str = env!("CARGO_PKG_VERSION");

/// The start of the PKCS #8 document of an Ed25519 key, before its 32 private bytes.
const ED25519_START: [u8; 16] = [
    0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20,
];

/// The text of `contracts/` at `path`, from the folder of this crate.
fn repository_file(path: &str) -> Vec<u8> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts");
    std::fs::read(folder.join(path)).unwrap()
}

/// The answer of a published file.
fn served(bytes: Vec<u8>) -> Reply {
    Reply::new(Status::Ok, ReplyBody::Json(bytes)).with_caching(Caching::Revalidate)
}

/// The answer for a path that names no file.
fn not_found() -> Reply {
    Reply::failure(Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND))
}

#[test]
fn con_27_4_the_schema_of_the_release_is_served_and_other_paths_are_not_found() {
    let door = plain_door();
    let schema = "schemas/ceyx.error.schema.json";
    let answer = get(&door, &format!("/contracts/{RELEASE}/{schema}"), &[]);
    assert_eq!(answer, served(repository_file(schema)));
    for target in [
        format!("/contracts/9.9.9/{schema}"),
        format!("/contracts/{RELEASE}/schemas/ceyx.none.schema.json"),
        format!("/contracts/{RELEASE}/schemas"),
        format!("/contracts/{RELEASE}x/{schema}"),
        "/assets/none.js".to_owned(),
        "/brand/none".to_owned(),
    ] {
        assert_eq!(get(&door, &target, &[]), not_found(), "{target}");
    }
}

#[test]
fn con_27_4_every_example_and_file_of_the_test_kit_is_served() {
    let door = plain_door();
    for path in [
        "examples/ceyx.activity_record/publish_attempted.json",
        "test-kit/ceyx.error/bad_request_id.json",
    ] {
        let answer = get(&door, &format!("/contracts/{RELEASE}/{path}"), &[]);
        assert_eq!(answer, served(repository_file(path)), "{path}");
    }
}

#[test]
fn con_27_4_the_design_tokens_are_the_one_file_under_tokens() {
    let door = plain_door();
    let answer = get(
        &door,
        &format!("/tokens/{RELEASE}/ceyx.design_tokens.json"),
        &[],
    );
    assert_eq!(
        answer,
        served(repository_file("design-tokens/ceyx.design_tokens.json"))
    );
    for target in [
        "/tokens/9.9.9/ceyx.design_tokens.json".to_owned(),
        format!("/tokens/{RELEASE}/other.json"),
        format!("/tokens/{RELEASE}/ceyx.design_tokens.json/x"),
    ] {
        assert_eq!(get(&door, &target, &[]), not_found(), "{target}");
    }
}

/// An invented Ed25519 key whose private bytes all start at `first`.
fn invented_key(first: u8) -> SigningKey {
    let mut document = ED25519_START.to_vec();
    document.extend((0..32).map(|offset| first.wrapping_add(offset)));
    SigningKey::from_pkcs8(&document).unwrap()
}

/// The answer of the key set of `keys`, each the JWK of its public key, in this order.
fn key_set_of(keys: &[&SigningKey]) -> Reply {
    let keys = keys.iter().map(|key| key.public_json_web_key()).collect();
    let set = Node::Object(vec![("keys".to_owned(), Node::List(keys))]);
    served(canonical_bytes(&set))
}

#[test]
fn sgn_11_2_while_a_key_is_replaced_both_are_published_in_the_order_of_the_configuration() {
    let door = plain_door().with_key_set(KeySet::new(&[invented_key(1), invented_key(33)]));
    let answer = get(&door, "/.well-known/ceyx-keys", &[]);
    let (old, new) = (invented_key(1), invented_key(33));
    assert_eq!(answer, key_set_of(&[&old, &new]));
    assert_ne!(answer, key_set_of(&[&new, &old]));
    assert_ne!(old.key_identifier(), new.key_identifier());
}

#[test]
fn sgn_11_2_the_old_key_leaves_only_when_the_configuration_drops_it() {
    let door = plain_door().with_key_set(KeySet::new(&[invented_key(33)]));
    let answer = get(&door, "/.well-known/ceyx-keys", &[]);
    assert_eq!(answer, key_set_of(&[&invented_key(33)]));
    assert_eq!(
        get(&plain_door(), "/.well-known/ceyx-keys", &[]),
        key_set_of(&[])
    );
}
