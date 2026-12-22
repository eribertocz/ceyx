//! Index (8.5, number 15): follows the feeds and keeps in memory what every server must know.
//! [`condemned`]: the condemned names of content, read from the last `condemn` step (STO-9.5).
//! [`follow`]: the follower of the registry and the feeds (STO-5.3, STO-5.8 to STO-5.10).
//! [`library`]: the entries, folders and grants, and the texts for search (STO-5.2, STO-5.4,
//! STO-5.12).
//! [`session`]: the sessions every server knows (SGN-4).
//! [`snapshot`]: snapshots of the index, and the start without one (STO-5.5, STO-5.16).

pub mod condemned;
pub mod follow;
pub mod library;
pub mod session;
pub mod snapshot;
