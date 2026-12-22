//! Cursors (CON-31.1, CON-31.2; test cases 13 and 14 of `contracts/http.md`).

mod pki;

use ceyx_clock_and_randomness::WallTime;

use super::{CursorKeys, CursorList, CursorPlace, read_cursor, write_cursor};

/// The first key of `keys.sessions` of the tests, invented.
const FIRST_KEY: &[u8] = b"0f0e0d0c0b0a09080706050403020100f0e0d0c0b0a090807060504030201000";

/// A second key, invented.
const SECOND_KEY: &[u8] = b"1111111111111111111111111111111111111111111111111111111111111111";

/// The instant the cursors of the tests are made: 2026-06-30T05:00:00Z.
fn made() -> WallTime {
    WallTime::from_unix_nanoseconds(1_782_795_600_000_000_000)
}

/// `hours` after [`made`].
fn after_hours(hours: i128, extra_milliseconds: i128) -> WallTime {
    WallTime::from_unix_nanoseconds(
        made().unix_nanoseconds() + (hours * 3_600_000 + extra_milliseconds) * 1_000_000,
    )
}

/// The place of the tests.
fn place() -> CursorPlace {
    CursorPlace {
        order_key: "2026-06-30T04:59:59.123Z".to_owned(),
        id: "01938f2a-0000-7000-8000-000000000011".to_owned(),
    }
}

/// A list of the person of the tests, asked with `parameters`.
fn list(parameters: &[u8]) -> CursorList<'_> {
    CursorList {
        route: "GET /activity",
        issuer: "https://id.example.test",
        subject: "ada",
        parameters,
    }
}

/// The keys of `values`.
fn keys(values: &[&[u8]]) -> CursorKeys {
    CursorKeys::from_configured(values).unwrap()
}

#[test]
fn con_31_1_con_31_2_a_cursor_reads_back_its_place_and_has_at_most_2_048_characters() {
    let keys = keys(&[FIRST_KEY]);
    let text = write_cursor(&keys, &place(), &list(b"act=import"), made()).unwrap();
    assert!(text.len() <= 2_048);
    assert!(!text.contains("01938f2a"));
    assert_eq!(
        read_cursor(&keys, &text, &list(b"act=import"), after_hours(24, 0)).unwrap(),
        place()
    );
}

#[test]
fn con_31_1_test_case_13_a_cursor_used_with_other_parameters_is_invalid() {
    let keys = keys(&[FIRST_KEY]);
    let text = write_cursor(&keys, &place(), &list(b"act=import"), made()).unwrap();
    let failure = read_cursor(&keys, &text, &list(b"act=move"), made()).unwrap_err();
    assert_eq!(failure.code_text(), "CYX_HTTP_CURSOR_INVALID");
}

#[test]
fn con_31_2_test_case_13_a_cursor_serves_only_the_route_and_the_person_it_was_made_for() {
    let keys = keys(&[FIRST_KEY]);
    let own = list(b"limit=50");
    let text = write_cursor(&keys, &place(), &own, made()).unwrap();
    assert_eq!(read_cursor(&keys, &text, &own, made()).unwrap(), place());
    let others = [
        CursorList {
            route: "GET /entries",
            ..own
        },
        CursorList {
            subject: "rui",
            ..own
        },
        CursorList {
            issuer: "https://other.example.test",
            ..own
        },
        // The same bytes one after another, divided at another place.
        CursorList {
            subject: "adal",
            parameters: b"imit=50",
            ..own
        },
    ];
    for other in others {
        let failure = read_cursor(&keys, &text, &other, made()).unwrap_err();
        assert_eq!(failure.code_text(), "CYX_HTTP_CURSOR_INVALID", "{other:?}");
    }
}

#[test]
fn con_31_2_test_case_13_a_cursor_altered_by_one_character_is_invalid() {
    let keys = keys(&[FIRST_KEY]);
    let text = write_cursor(&keys, &place(), &list(b""), made()).unwrap();
    for index in 0..text.len() {
        let mut altered = text.clone().into_bytes();
        altered[index] = if altered[index] == b'0' { b'1' } else { b'0' };
        let altered = String::from_utf8(altered).unwrap();
        let failure = read_cursor(&keys, &altered, &list(b""), made()).unwrap_err();
        assert_eq!(failure.code_text(), "CYX_HTTP_CURSOR_INVALID", "{index}");
    }
    for text in ["", "zz", &"a".repeat(2_049)] {
        let failure = read_cursor(&keys, text, &list(b""), made()).unwrap_err();
        assert_eq!(failure.code_text(), "CYX_HTTP_CURSOR_INVALID");
    }
}

#[test]
fn con_31_2_a_cursor_older_than_24_hours_is_invalid() {
    let keys = keys(&[FIRST_KEY]);
    let text = write_cursor(&keys, &place(), &list(b""), made()).unwrap();
    let failure = read_cursor(&keys, &text, &list(b""), after_hours(24, 1)).unwrap_err();
    assert_eq!(failure.code_text(), "CYX_HTTP_CURSOR_INVALID");
}

#[test]
fn con_31_2_test_case_14_a_cursor_of_server_1_is_accepted_by_server_2_with_any_key_of_the_list() {
    let first = keys(&[FIRST_KEY, SECOND_KEY]);
    let text = write_cursor(&first, &place(), &list(b""), made()).unwrap();
    let second = keys(&[FIRST_KEY, SECOND_KEY]);
    assert_eq!(
        read_cursor(&second, &text, &list(b""), made()).unwrap(),
        place()
    );
    let rotated = keys(&[SECOND_KEY, FIRST_KEY]);
    assert_eq!(
        read_cursor(&rotated, &text, &list(b""), made()).unwrap(),
        place()
    );
    let other = keys(&[SECOND_KEY]);
    let failure = read_cursor(&other, &text, &list(b""), made()).unwrap_err();
    assert_eq!(failure.code_text(), "CYX_HTTP_CURSOR_INVALID");
}

#[test]
fn con_31_2_the_keys_are_64_lowercase_hexadecimal_digits_and_their_debug_shows_none() {
    assert!(CursorKeys::from_configured(&[]).is_err());
    assert!(CursorKeys::from_configured(&[b"ABCD"]).is_err());
    let upper = FIRST_KEY.to_ascii_uppercase();
    assert!(CursorKeys::from_configured(&[&upper]).is_err());
    assert_eq!(
        format!("{:?}", keys(&[FIRST_KEY, SECOND_KEY])),
        "CursorKeys(2)"
    );
}

#[test]
fn con_31_2_a_place_holding_a_line_break_is_never_written() {
    let keys = keys(&[FIRST_KEY]);
    let mut place = place();
    place.id.push('\n');
    assert_eq!(
        write_cursor(&keys, &place, &list(b""), made()).unwrap_err(),
        ceyx_contracts::error::Failure::internal()
    );
    place.id = "a".repeat(1_100);
    assert_eq!(
        write_cursor(&keys, &place, &list(b""), made()).unwrap_err(),
        ceyx_contracts::error::Failure::internal()
    );
}

#[test]
fn con_31_2_a_checked_text_without_three_fields_or_a_made_instant_is_invalid() {
    use ceyx_crypto::hmac_sha256;

    let derived = hmac_sha256(
        &(0..32)
            .map(|index| {
                u8::from_str_radix(
                    std::str::from_utf8(&FIRST_KEY[index * 2..index * 2 + 2]).unwrap(),
                    16,
                )
                .unwrap()
            })
            .collect::<Vec<_>>(),
        b"ceyx cursor",
    );
    let keys = keys(&[FIRST_KEY]);
    for content in [
        &b"1782795600000\nonly two"[..],
        b"soon\na\nb",
        b"1\na\nb\nc",
        b"1782795600000\n\xff\nb",
        b"1782795600000\na\n\xff",
    ] {
        let mut message = content.to_vec();
        message.extend_from_slice(b"\n13\nGET /activity\n23\nhttps://id.example.test\n3\nada\n0\n");
        let mut bytes = content.to_vec();
        bytes.extend_from_slice(&hmac_sha256(&derived, &message));
        let text = bytes.iter().fold(String::new(), |mut text, byte| {
            let _ = std::fmt::Write::write_fmt(&mut text, format_args!("{byte:02x}"));
            text
        });
        let failure = read_cursor(&keys, &text, &list(b""), made()).unwrap_err();
        assert_eq!(failure.code_text(), "CYX_HTTP_CURSOR_INVALID");
    }
    assert!(read_cursor(&keys, "abc", &list(b""), made()).is_err());
}

/// The secrets of `keys.sessions` read from a configuration whose one key is [`FIRST_KEY`].
struct OneKey;

impl ceyx_configuration::SecretSource for OneKey {
    fn read_file(&self, path: &std::path::Path) -> Option<Vec<u8>> {
        match path.to_str()? {
            "/run/ceyx/certificate.pem" => {
                Some(format!("{}{}", pki::CERTIFICATE, pki::AUTHORITY).into_bytes())
            }
            "/run/ceyx/key.pem" => Some(pki::KEY.as_bytes().to_vec()),
            _ => None,
        }
    }

    fn read_variable(&self, name: &str) -> Option<String> {
        Some(if name == "CEYX_SESSION_KEY" {
            String::from_utf8(FIRST_KEY.to_vec()).unwrap()
        } else {
            "invented-client-secret".to_owned()
        })
    }
}

#[test]
fn con_31_2_the_keys_are_those_of_keys_sessions() {
    let folder = if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    };
    let text = format!(
        "[storage]\nfolder = {folder}\n\n\
         [server]\naddress = \"https://ceyx.example.com\"\n\
         tls_certificate = {{ file = \"/run/ceyx/certificate.pem\" }}\n\
         tls_key = {{ file = \"/run/ceyx/key.pem\" }}\n\n\
         [identity]\nissuer = \"https://id.example.com\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = [{{ env = \"CEYX_SESSION_KEY\" }}]\n\n\
         [accipiter]\nresource = \"https://accipiter.example.com\"\n"
    );
    let configuration =
        ceyx_configuration::read(&text, &ceyx_configuration::Registry::installation_0_2_0())
            .unwrap();
    let secrets = ceyx_configuration::read_secrets(&configuration, &OneKey).unwrap();
    let from_secrets = CursorKeys::from_secrets(&secrets).unwrap();
    let text = write_cursor(&from_secrets, &place(), &list(b""), made()).unwrap();
    assert_eq!(
        read_cursor(&keys(&[FIRST_KEY]), &text, &list(b""), made()).unwrap(),
        place()
    );
    assert!(CursorKeys::from_secrets(&ceyx_configuration::Secrets::default()).is_err());
}

#[test]
fn con_31_1_con_31_2_test_case_40_the_longest_name_of_a_list_fits_in_a_cursor() {
    let keys = keys(&[FIRST_KEY]);
    let longest = CursorPlace {
        order_key: "\u{1f600}".repeat(200),
        id: "a".repeat(64),
    };
    let text = write_cursor(&keys, &longest, &list(b""), made()).unwrap();
    assert!(text.len() > 512 && text.len() <= 2_048, "{}", text.len());
    let read = read_cursor(&keys, &text, &list(b""), made());
    assert_eq!(read.unwrap(), longest);
}
