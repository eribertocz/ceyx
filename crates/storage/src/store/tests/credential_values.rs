//! The values of a temporary set and what shows them (STO-4.19, STO-4.21).

use super::credentials_rig::{IN_ONE_HOUR, role_answer, variables};
use super::s3_neighbor::keys_with;
use crate::store::role_answer::read_role_answer;
use crate::store::s3_time::parse_expiry;
use crate::store::signing_keys::SigningKeys;
use crate::store::temporary_set::{AnswerValues, AttemptFailed, TemporarySet};
use crate::store::{CredentialSource, InstanceRole, TokenServiceAddress, WebIdentity};

/// 2026-12-11T10:00:00Z, in nanoseconds.
const EXAMPLE_EXPIRY: i128 = 1_796_983_200_000_000_000;

/// The set of the key identifier `key`, expiring at `expiry`.
fn set(key: &str, expiry: &str) -> Result<TemporarySet, AttemptFailed> {
    TemporarySet::new(AnswerValues {
        key_identifier: key.to_owned(),
        secret_key: "secret-value".to_owned(),
        session_token: "session-value".to_owned(),
        expiry: expiry.to_owned(),
    })
}

#[test]
fn sto_4_19_the_forms_of_an_expiry() {
    let whole = parse_expiry(b"2026-12-11T10:00:00Z").unwrap();
    assert_eq!(whole.unix_nanoseconds(), EXAMPLE_EXPIRY);
    let half = parse_expiry(b"2026-12-11T10:00:00.5Z").unwrap();
    assert_eq!(half.unix_nanoseconds(), EXAMPLE_EXPIRY + 500_000_000);
    let nine = parse_expiry(b"2026-12-11T10:00:00.000000001Z").unwrap();
    assert_eq!(nine.unix_nanoseconds(), EXAMPLE_EXPIRY + 1);
    for refused in [
        "2026-12-11T10:00:00+00:00",
        "2026-02-30T10:00:00Z",
        "2026-12-11T10:00:00.Z",
        "2026-12-11T10:00:00.1234567890Z",
        "2026-12-11 10:00:00Z",
        "2026-13-11T10:00:00Z",
        "2026-12-11T24:00:00Z",
        "2026-12-11T10:00:00z",
    ] {
        assert!(parse_expiry(refused.as_bytes()).is_none(), "{refused}");
    }
    assert!(set("AKIDTEMP", "2026-12-11T10:00:00Z").is_ok());
    assert!(set("AKIDTEMP", "2026-12-11T10:00:00.5Z").is_ok());
    assert_eq!(
        set("AKIDTEMP", "2026-12-11T10:00:00+00:00").err(),
        Some(AttemptFailed)
    );
    assert_eq!(
        set("AKIDTEMP", "2026-02-30T10:00:00Z").err(),
        Some(AttemptFailed)
    );
    assert_eq!(set("", "2026-12-11T10:00:00Z").err(), Some(AttemptFailed));
    assert_eq!(
        set("AKID TEMP", "2026-12-11T10:00:00Z").err(),
        Some(AttemptFailed)
    );
}

/// The `Debug` of a web identity and of two instance roles, built from variables that each
/// hold a value a test looks for.
fn debug_of_sources() -> [String; 3] {
    let address = TokenServiceAddress::new("https://sts.example.test").unwrap();
    let web_pairs = vec![
        ("AWS_WEB_IDENTITY_TOKEN_FILE", "/run/secret-path".to_owned()),
        ("AWS_ROLE_ARN", "arn:aws:iam::1:role/secret-role".to_owned()),
        ("AWS_ROLE_SESSION_NAME", "secret-session".to_owned()),
    ];
    let container_pairs = vec![
        (
            "AWS_CONTAINER_CREDENTIALS_FULL_URI",
            "http://127.0.0.1/secret-uri".to_owned(),
        ),
        (
            "AWS_CONTAINER_AUTHORIZATION_TOKEN",
            "secret-authorization".to_owned(),
        ),
    ];
    [
        format!(
            "{:?}",
            CredentialSource::WebIdentity(WebIdentity::from_environment(
                address,
                &variables(web_pairs)
            ))
        ),
        format!(
            "{:?}",
            InstanceRole::from_environment(&variables(container_pairs))
        ),
        format!(
            "{:?}",
            InstanceRole::from_environment(&variables(Vec::new()))
        ),
    ]
}

#[test]
fn sto_4_19_the_debug_of_a_set_and_of_each_source_shows_no_value() {
    let temporary = set("AKIDSHOWN", "2026-12-11T10:00:00Z").unwrap();
    assert_eq!(temporary.session_token(), Some("session-value"));
    let static_keys = CredentialSource::StaticKeys(keys_with(Some("secret-token")));
    let shown = [format!("{temporary:?}"), format!("{static_keys:?}")];
    for text in shown.into_iter().chain(debug_of_sources()) {
        for value in [
            "AKID",
            "secret",
            "session",
            "/run",
            "arn:",
            "127.0.0.1",
            "2026",
        ] {
            assert!(!text.contains(value), "{text}");
        }
    }
}

#[test]
fn sto_4_21_the_answer_of_the_role_endpoint() {
    let read = read_role_answer(&role_answer("AKIDROLE", IN_ONE_HOUR)).unwrap();
    assert_eq!(read.key_identifier(), "AKIDROLE");
    assert_eq!(read.secret_key(), "secret-AKIDROLE");
    assert_eq!(read.session_token(), Some("session-AKIDROLE"));
    let number = String::from_utf8(role_answer("AKIDROLE", IN_ONE_HOUR))
        .unwrap()
        .replace(r#""Token":"session-AKIDROLE""#, r#""Token":12"#);
    assert_eq!(
        read_role_answer(number.as_bytes()).err(),
        Some(AttemptFailed)
    );
    let null = String::from_utf8(role_answer("AKIDROLE", IN_ONE_HOUR))
        .unwrap()
        .replace(r#""Code":"Success""#, r#""Code":null"#);
    assert_eq!(read_role_answer(null.as_bytes()).err(), Some(AttemptFailed));
    let missing =
        br#"{"AccessKeyId":"A","SecretAccessKey":"B","Expiration":"2026-12-11T10:00:00Z"}"#;
    assert_eq!(read_role_answer(missing).err(), Some(AttemptFailed));
}
