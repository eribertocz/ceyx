//! Index (8.5, number 15): follows the feeds and keeps in memory what every server must know.
//! [`follow`]: the follower of the registry and the feeds (STO-5.3, STO-5.8 to STO-5.10).
//! [`session`]: the sessions every server knows (SGN-4).

pub mod follow;
pub mod library;
pub mod session;
pub mod snapshot;
