//! An invented certificate authority, a certificate of `ceyx.example` it signed, its key,
//! and another key: test data of the TLS tests (TST-1.5).

/// The certificate of the invented authority, which the test clients trust.
pub(super) const AUTHORITY: &str = "\
-----BEGIN CERTIFICATE-----\n\
MIIBqjCCAVGgAwIBAgIUfBEf4nLAvvNr2drYvMUCv9UiWz8wCgYIKoZIzj0EAwIw\n\
IjEgMB4GA1UEAwwXSW52ZW50ZWQgdGVzdCBhdXRob3JpdHkwIBcNMjYxMjEzMTg1\n\
MzM2WhgPMjEyNjExMTkxODUzMzZaMCIxIDAeBgNVBAMMF0ludmVudGVkIHRlc3Qg\n\
YXV0aG9yaXR5MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAELY6VV/MND1LQHKUv\n\
saDb9YeassOExtIlhHfutPC1iJscZ6QjXhLmaexIERq0CwDbc1rYeBigSHqofIVN\n\
WWvfhaNjMGEwHQYDVR0OBBYEFMQnBB2GoUxiSvIwB4jAo7zkWP1ZMB8GA1UdIwQY\n\
MBaAFMQnBB2GoUxiSvIwB4jAo7zkWP1ZMA8GA1UdEwEB/wQFMAMBAf8wDgYDVR0P\n\
AQH/BAQDAgIEMAoGCCqGSM49BAMCA0cAMEQCIBeJuDO03RNyEzKY7UVUp6gdQ1Hh\n\
0eMblcqsEGZ2t2xjAiBtreCba4tElD4KyUoGZDibomRGLsfHvWqxVPmHV5WlrQ==\n\
-----END CERTIFICATE-----\n";

/// The certificate of `ceyx.example`, signed by the authority.
pub(super) const CERTIFICATE: &str = "\
-----BEGIN CERTIFICATE-----\n\
MIIByjCCAXCgAwIBAgIUIL6+jgoaVodMMryZlvGUgnl/olIwCgYIKoZIzj0EAwIw\n\
IjEgMB4GA1UEAwwXSW52ZW50ZWQgdGVzdCBhdXRob3JpdHkwIBcNMjYxMjEzMTg1\n\
MzM2WhgPMjEyNjExMTkxODUzMzZaMBcxFTATBgNVBAMMDGNleXguZXhhbXBsZTBZ\n\
MBMGByqGSM49AgEGCCqGSM49AwEHA0IABGlY3G+odW+EWESdZMNbUaqaKS/54Kub\n\
JMZjQiUAHm9shp1NtrfyJh3LOiNxqcKfB9+GLw6xZK2VicjlR6KGcK6jgYwwgYkw\n\
FwYDVR0RBBAwDoIMY2V5eC5leGFtcGxlMAkGA1UdEwQCMAAwEwYDVR0lBAwwCgYI\n\
KwYBBQUHAwEwDgYDVR0PAQH/BAQDAgeAMB0GA1UdDgQWBBTmTWy5nOmYGdcRQ8PC\n\
MNzfHPn7ODAfBgNVHSMEGDAWgBTEJwQdhqFMYkryMAeIwKO85Fj9WTAKBggqhkjO\n\
PQQDAgNIADBFAiAKGc8BsGIcCOEt+bJuGYGy90MT6gUk/OoyVqYqU1JtawIhAP/l\n\
BlpJ6fJTb2Xw6dJtp9Gs4jclc9Ojghgq0hqD948t\n\
-----END CERTIFICATE-----\n";

/// The key of the certificate of `ceyx.example`.
pub(super) const KEY: &str = "\
-----BEGIN PRIVATE KEY-----\n\
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQg3KS3Vop/TfReVZ5y\n\
WTnj/R1P0K7g+FhsCizQsZUf/YChRANCAARpWNxvqHVvhFhEnWTDW1Gqmikv+eCr\n\
myTGY0IlAB5vbIadTba38iYdyzojcanCnwffhi8OsWStlYnI5UeihnCu\n\
-----END PRIVATE KEY-----\n";

/// A key that is not the key of the certificate.
pub(super) const OTHER_KEY: &str = "\
-----BEGIN PRIVATE KEY-----\n\
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQgCgR7hq0vSKicPQ8b\n\
pdzvxyJ4S3gxfpXej7atD+oHX0yhRANCAASH5vmCz3YcDL/ClAwgqqLYwhqKAjOc\n\
rkM9HyRvlr6qZJI3Fb+h1xFiVQW4zBiu9btuSf5A8paCF946OJN97G5x\n\
-----END PRIVATE KEY-----\n";
