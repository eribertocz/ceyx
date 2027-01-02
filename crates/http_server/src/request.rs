//! The head of a request, the answer of a refusal and what an accepted request holds.

use crate::download::DownloadWork;
use crate::event_stream::EventStream;
use crate::route::Route;

/// The head of a request, as received: nothing of it is decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestHead {
    /// The text of the method.
    pub method: String,
    /// The request target as received: the path and the query.
    pub target: String,
    /// Each header line in order, a name and its value; a name may repeat. Names are compared
    /// without regard to ASCII case.
    pub headers: Vec<(String, Vec<u8>)>,
}

impl RequestHead {
    /// The values of the header lines named `name`, in order.
    pub(crate) fn values(&self, name: &'static str) -> impl Iterator<Item = &[u8]> {
        self.headers
            .iter()
            .filter(move |(header_name, _)| header_name.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_slice())
    }

    /// The value of the only header line named `name`: `None` when there is none or several.
    #[must_use]
    pub fn only_value(&self, name: &'static str) -> Option<&[u8]> {
        let mut values = self.values(name);
        let first = values.next()?;
        values.next().is_none().then_some(first)
    }

    /// Whether a header line is named `name`.
    pub(crate) fn has(&self, name: &'static str) -> bool {
        self.values(name).next().is_some()
    }
}

/// An answer: its status, its header lines in order and its body.
#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    /// The status code.
    pub status: u16,
    /// The header lines, in order.
    pub headers: Vec<(String, String)>,
    /// The body; empty when the answer has none.
    pub body: Vec<u8>,
    /// The event stream whose messages are the body, which is then empty, or `None` when there
    /// is no stream (CON-33.6).
    pub(crate) stream: Option<EventStream>,
    /// What writes the stream of a download: it runs in the course of the request (CON-67.7).
    pub(crate) work: Option<DownloadWork>,
}

/// The contract major versions the server supports (CON-29.4, CON-1.17).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ContractMajor {
    /// Major version 1, the newest.
    One,
}

impl ContractMajor {
    /// Every supported major, oldest first.
    pub const SUPPORTED: [Self; 1] = [Self::One];

    /// The newest supported major: the one used when a request names none.
    pub const NEWEST: Self = Self::One;

    /// The number of the major.
    #[must_use]
    pub const fn number(self) -> u16 {
        match self {
            Self::One => 1,
        }
    }
}

/// What a request that passed the checks found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcceptedRoute<'table> {
    /// A route of the table.
    Route(&'table Route),
    /// A screen path (CON-27.3).
    Screen,
}

/// A request that passed the checks 1 to 5 of CON-26.8, handed back to its caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Accepted<'table> {
    /// The route found.
    pub route: AcceptedRoute<'table>,
    /// The contract major used, under `/api` and `/program` only (CON-29.4).
    pub contract_major: Option<ContractMajor>,
}
