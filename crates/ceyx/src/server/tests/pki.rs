//! An invented certificate of `ceyx.example` and its key: test data of the step
//! `server.listen` (TST-1.5).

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
