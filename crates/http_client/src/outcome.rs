//! How an outbound call can end without an answer.

/// The outcome of a call that gave no answer. It is not a code: each caller turns it into its
/// own (PRF-4.1, "Ends as").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutboundFailure {
    /// No connection was made: refused, name not found, the 2 s of connecting (PRF-4.2), TLS
    /// refused.
    Unreachable,
    /// The time limit of the call passed before the last byte of the answer.
    TimedOut,
    /// The connection was made and then failed, before or while the answer was read.
    Broken,
    /// No byte of an open answer came for the 30 s of PRF-4.5.
    Silent,
    /// The answer body passed the maximum the request allows.
    AnswerTooLarge,
}
