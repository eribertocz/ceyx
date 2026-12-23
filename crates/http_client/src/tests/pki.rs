//! An invented certificate authority, a certificate of `localhost` it signed and its key: test
//! data of the trusted authorities (TST-1.5, REL-3.3).

/// The certificate of the invented authority.
pub(super) const AUTHORITY: &str = "\
-----BEGIN CERTIFICATE-----\n\
MIIBqzCCAVGgAwIBAgIUebmxUebFLEx/BNXaLE8jpVbA/3owCgYIKoZIzj0EAwIw\n\
IjEgMB4GA1UEAwwXSW52ZW50ZWQgdGVzdCBhdXRob3JpdHkwIBcNMjYxMjIzMDIz\n\
MzU2WhgPMjEyNjExMjkwMjMzNTZaMCIxIDAeBgNVBAMMF0ludmVudGVkIHRlc3Qg\n\
YXV0aG9yaXR5MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEIiudcGbvCUol7mX1\n\
KxqVWxkHYt5NchwBtonykByFred3ctkMCxXJ5S5UPBeXMgx3aW3jS4GuiUJs1Yfe\n\
UWp5u6NjMGEwHQYDVR0OBBYEFNvRFysmeFQNGK6zPnplDFHQGDqaMB8GA1UdIwQY\n\
MBaAFNvRFysmeFQNGK6zPnplDFHQGDqaMA8GA1UdEwEB/wQFMAMBAf8wDgYDVR0P\n\
AQH/BAQDAgIEMAoGCCqGSM49BAMCA0gAMEUCIQCUa3ij7IQEeVcHJxdFCNaSmlx6\n\
13DggcRFDhQjovPkBQIgd8BgVgwrX8aPyUeeylxpLKVs/eqkqPuGz4wYI3gG/uc=\n\
-----END CERTIFICATE-----\n";

/// The certificate of `localhost` and `127.0.0.1`, signed by the authority.
pub(super) const CERTIFICATE: &str = "\
-----BEGIN CERTIFICATE-----\n\
MIIByTCCAXCgAwIBAgIUF1Fcjelj0OZOYr4Kk3tQ5gOgntcwCgYIKoZIzj0EAwIw\n\
IjEgMB4GA1UEAwwXSW52ZW50ZWQgdGVzdCBhdXRob3JpdHkwIBcNMjYxMjIzMDIz\n\
MzU2WhgPMjEyNjExMjkwMjMzNTZaMBQxEjAQBgNVBAMMCWxvY2FsaG9zdDBZMBMG\n\
ByqGSM49AgEGCCqGSM49AwEHA0IABFlwNQUZoSJ5kYrs23bWxOx5r9uzx+QyMVic\n\
mjRRoDHzcQjEgZTtsmU8xknknokk4y0Sc1z+8+GzEFxxcn8FqiajgY8wgYwwGgYD\n\
VR0RBBMwEYIJbG9jYWxob3N0hwR/AAABMAkGA1UdEwQCMAAwEwYDVR0lBAwwCgYI\n\
KwYBBQUHAwEwDgYDVR0PAQH/BAQDAgeAMB0GA1UdDgQWBBQ37MMN+6B+GWmKGnRK\n\
YJ2t9Z/x4DAfBgNVHSMEGDAWgBTb0RcrJnhUDRiusz56ZQxR0Bg6mjAKBggqhkjO\n\
PQQDAgNHADBEAiBdhubrPlpaTDBAcUwkTOcQQr8uAVr8hZZqd7Oe34tZCAIgYxYT\n\
3CG9HmtdiuWIXkF2MAFsP5hEloIoZ/EKpwc0hhg=\n\
-----END CERTIFICATE-----\n";

/// The key of [`CERTIFICATE`].
pub(super) const KEY: &str = "\
-----BEGIN PRIVATE KEY-----\n\
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQg8SG2GYZ506EhzBqE\n\
RTs++czd7wqRZHlHPJlSdXoPkYKhRANCAARZcDUFGaEieZGK7Nt21sTsea/bs8fk\n\
MjFYnJo0UaAx83EIxIGU7bJlPMZJ5J6JJOMtEnNc/vPhsxBccXJ/Baom\n\
-----END PRIVATE KEY-----\n";
