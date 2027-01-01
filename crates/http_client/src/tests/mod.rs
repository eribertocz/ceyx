//! The tests of the HTTP client door: the calls, their limits (PRF-4.2 to PRF-4.9,
//! PRF-4.13) and the exchange with a neighbor written here.

mod connecting;
mod limits;
mod neighbor;
mod open_answers;
mod pki;
mod probe;
mod requests;
mod telemetry_export;
mod time_limits;
mod trusted_authorities;
