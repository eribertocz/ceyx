//! The signature of a request (STO-4.13), on the examples of the AWS documentation.

use ceyx_clock_and_randomness::WallTime;

use crate::store::StaticKeys;
use crate::store::s3_time::{amz_date, parse_imf_fixdate};
use crate::store::signature::{SignedParts, authorization};

/// 2013-05-24T00:00:00Z.
const EXAMPLE_TIME: i128 = 1_369_353_600_000_000_000;

/// The SHA-256 of no bytes.
const EMPTY_HASH: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

/// The keys of the AWS examples.
fn example_keys() -> StaticKeys {
    StaticKeys::from_file_text("AKIAIOSFODNN7EXAMPLE\nwJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY\n")
        .unwrap()
}

/// The headers `pairs`, owned.
fn owned(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

/// The authorization of a `GET` of `path` and `query`, with `extra` headers beside the three
/// that every request signs.
fn example_authorization(path: &str, query: &[(&str, &str)], extra: &[(&str, &str)]) -> String {
    let mut headers = owned(&[
        ("host", "examplebucket.s3.amazonaws.com"),
        ("x-amz-content-sha256", EMPTY_HASH),
        ("x-amz-date", "20130524T000000Z"),
    ]);
    headers.extend(owned(extra));
    let query = owned(query);
    let parts = SignedParts {
        method: "GET",
        path,
        query: &query,
        headers: &headers,
        body_hash: EMPTY_HASH,
    };
    let time = WallTime::from_unix_nanoseconds(EXAMPLE_TIME);
    authorization(&parts, time, "us-east-1", &example_keys()).unwrap()
}

#[test]
fn sto_4_13_the_aws_example_of_get_object() {
    let value = example_authorization("/test.txt", &[], &[("range", "bytes=0-9")]);
    assert_eq!(
        value,
        "AWS4-HMAC-SHA256 Credential=AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request, \
         SignedHeaders=host;range;x-amz-content-sha256;x-amz-date, \
         Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
    );
}

#[test]
fn sto_4_13_the_aws_example_of_a_list() {
    let value = example_authorization("/", &[("prefix", "J"), ("max-keys", "2")], &[]);
    assert!(value.ends_with(
        "SignedHeaders=host;x-amz-content-sha256;x-amz-date, \
         Signature=34b48302e7b5fa45bde8084f4b7868a86f0a534bc59db6670ed5711ef69dc6f7"
    ));
}

#[test]
fn sto_4_13_x_amz_date_is_the_basic_form_of_the_wall_time() {
    let time = WallTime::from_unix_nanoseconds(EXAMPLE_TIME + 3_723_999_999_999);
    assert_eq!(amz_date(time).unwrap(), "20130524T010203Z");
}

#[test]
fn sto_4_14_imf_fixdate_is_read_and_other_forms_are_not() {
    let read = parse_imf_fixdate(b"Fri, 24 May 2013 01:02:03 GMT").unwrap();
    assert_eq!(read.unix_nanoseconds(), EXAMPLE_TIME + 3_723_000_000_000);
    for text in [
        "Sat, 24 May 2013 01:02:03 GMT",
        "Friday, 24-May-13 01:02:03 GMT",
        "Fri May 24 01:02:03 2013",
        "Fri, 31 Jun 2013 01:02:03 GMT",
        "Fri, 24 May 2013 24:02:03 GMT",
        "Fri, 24 May 2013 01:02:03 UTC",
        "2013-05-24",
    ] {
        assert!(parse_imf_fixdate(text.as_bytes()).is_none(), "{text}");
    }
}
