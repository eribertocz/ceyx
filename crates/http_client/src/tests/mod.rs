//! The tests of the HTTP client door: the calls, their limits (PRF-4.2, PRF-4.6, PRF-4.7,
//! PRF-4.9, PRF-4.13) and the exchange with a neighbor written here.

mod connecting;
mod limits;
mod neighbor;
mod pki;
mod probe;
mod requests;
mod telemetry_export;
mod time_limits;
mod trusted_authorities;
