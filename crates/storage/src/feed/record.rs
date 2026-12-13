//! The records of a feed, typed, and their fields as a `ceyx.feed_records` holds them
//! (STO-5.11, STO-5.15, STO-7.5, CON-39.2).

use ceyx_contracts::document::patterns::is_version;
use ceyx_contracts::document::{ContractName, Node, SafeInteger};
use ceyx_contracts::generated::{FeedRecordsRecord, FeedRecordsRecordKind, Identity, Instant};
use ceyx_http_server::ReleaseVersion;

use crate::sequence::{SequenceName, StepNumber};

/// The longest version, in characters (CON-39.2, CON-40.1).
const LONGEST_VERSION: usize = 32;

/// The smallest and the largest layout number of a sign of life (CON-39.2).
const LAYOUTS: std::ops::RangeInclusive<u16> = 1..=999;

/// A version `MAJOR.MINOR.PATCH`: of Ceyx, or of a contract (CON-39.2, CON-40.1).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Version(String);

impl Version {
    /// The version written `text`, or `None` when it is not `MAJOR.MINOR.PATCH` of at most 32
    /// characters, each part `0` or a decimal without a leading zero.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        (text.len() <= LONGEST_VERSION && is_version(text)).then(|| Self(text.to_owned()))
    }

    /// The text of the version.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<ReleaseVersion> for Version {
    fn from(version: ReleaseVersion) -> Self {
        Self(version.to_string())
    }
}

/// A layout a server writes: 1 to 999 (STO-7.5, CON-39.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Layout(u16);

impl Layout {
    /// The layout `number`, or `None` outside 1 to 999.
    #[must_use]
    pub fn new(number: u16) -> Option<Self> {
        LAYOUTS.contains(&number).then_some(Self(number))
    }

    /// The number of the layout.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

/// A contract a server reads, and the version it reads (STO-7.5, CON-39.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractRead {
    /// A contract of "Contracts Ceyx owns".
    pub contract: ContractName,
    /// Its version.
    pub version: Version,
}

/// How an announced act ended (STO-5.8, STO-3.16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// `done`: the act created its step.
    Done,
    /// `abandoned`: the act will not create its step.
    Abandoned,
}

/// A notice: a record that announces nothing (STO-5.11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// `draft_step`: the last step of a draft (STO-5.6).
    DraftStep {
        /// The sequence of the draft.
        sequence: SequenceName,
        /// Its last step.
        number: StepNumber,
    },
    /// `work_step`: a step of a work sequence (STO-7.4).
    WorkStep {
        /// The work sequence.
        sequence: SequenceName,
        /// The step.
        number: StepNumber,
    },
    /// `session_step`: a step of a session after its first, the step that ends it included
    /// (CON-39.2, CON-14.12).
    SessionStep {
        /// The sequence of the session.
        sequence: SequenceName,
        /// The step.
        number: StepNumber,
    },
    /// `presence`: a session present in a draft (STO-7.3).
    Presence {
        /// The sequence of the draft.
        draft: SequenceName,
        /// The name of the session (STO-7.6).
        session: Identity,
        /// The instant of the presence.
        at: Instant,
    },
}

/// A record of a feed (STO-5.15, CON-39.2): a kind of the closed list, with identifiers and
/// numbers only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FeedRecord {
    /// `announcement`: the act about to create step `number` of `sequence` (STO-5.1).
    Announcement {
        /// The sequence of the act.
        sequence: SequenceName,
        /// The step the act is about to create.
        number: StepNumber,
    },
    /// `done`: how the announced act ended (STO-5.8).
    Done {
        /// The sequence of the act.
        sequence: SequenceName,
        /// The step it announced.
        number: StepNumber,
        /// How it ended.
        outcome: Outcome,
    },
    /// `notice` (STO-5.11).
    Notice(Notice),
    /// `alive`: a sign of life (STO-7.5).
    Alive {
        /// The Ceyx version of the server.
        version: Version,
        /// The layouts it writes, 1 to 16.
        layouts: Vec<Layout>,
        /// The contract versions it reads, 1 to 64.
        contracts: Vec<ContractRead>,
        /// The hash of its configuration of roles and keys.
        configuration: Identity,
    },
    /// `leaving`: the last record of a feed (STO-7.8).
    Leaving,
    /// `closed`: written by another server that closes the feed (STO-5.9).
    Closed,
}

impl FeedRecord {
    /// Whether the record ends a feed: `leaving` or `closed`.
    #[must_use]
    pub const fn ends_the_feed(&self) -> bool {
        matches!(self, Self::Leaving | Self::Closed)
    }
}

/// The text of a field.
fn text(value: &str) -> Node {
    Node::Text(value.to_owned())
}

/// The integer of a step number, which 12 digits keep safe.
fn number_node(number: StepNumber) -> Option<Node> {
    i64::try_from(number.get())
        .ok()
        .and_then(SafeInteger::new)
        .map(Node::Integer)
}

/// The object of `fields`.
fn object(fields: Vec<(&str, Node)>) -> Node {
    Node::Object(
        fields
            .into_iter()
            .map(|(name, node)| (name.to_owned(), node))
            .collect(),
    )
}

/// The fields of a record that names step `number` of `sequence`, after `head`.
fn step_fields<'a>(
    head: Vec<(&'a str, Node)>,
    sequence: &SequenceName,
    number: StepNumber,
) -> Option<Vec<(&'a str, Node)>> {
    let mut fields = head;
    fields.push(("sequence", text(sequence.as_str())));
    fields.push(("number", number_node(number)?));
    Some(fields)
}

/// The record of a `ceyx.feed_records` that writes `record`, with exactly the fields of
/// CON-39.2, or `None` when a number is not a safe integer, which its type excludes.
pub(super) fn record_entry(record: &FeedRecord) -> Option<FeedRecordsRecord> {
    Some(FeedRecordsRecord {
        kind: kind_of(record),
        as_read: record_node(record)?,
    })
}

/// The kind of `record`.
const fn kind_of(record: &FeedRecord) -> FeedRecordsRecordKind {
    match record {
        FeedRecord::Announcement { .. } => FeedRecordsRecordKind::Announcement,
        FeedRecord::Done { .. } => FeedRecordsRecordKind::Done,
        FeedRecord::Notice(_) => FeedRecordsRecordKind::Notice,
        FeedRecord::Alive { .. } => FeedRecordsRecordKind::Alive,
        FeedRecord::Leaving => FeedRecordsRecordKind::Leaving,
        FeedRecord::Closed => FeedRecordsRecordKind::Closed,
    }
}

/// The object of `record`, with exactly the fields of CON-39.2.
fn record_node(record: &FeedRecord) -> Option<Node> {
    let fields = match record {
        FeedRecord::Announcement { sequence, number } => {
            step_fields(vec![("kind", text("announcement"))], sequence, *number)?
        }
        FeedRecord::Done {
            sequence,
            number,
            outcome,
        } => {
            let mut fields = step_fields(vec![("kind", text("done"))], sequence, *number)?;
            fields.push(("outcome", text(outcome_text(*outcome))));
            fields
        }
        FeedRecord::Notice(notice) => notice_fields(notice)?,
        FeedRecord::Alive {
            version,
            layouts,
            contracts,
            configuration,
        } => vec![
            ("kind", text("alive")),
            ("version", text(version.as_str())),
            ("layouts", layout_list(layouts)?),
            (
                "contracts",
                Node::List(contracts.iter().map(contract_node).collect()),
            ),
            ("configuration", text(configuration.as_str())),
        ],
        FeedRecord::Leaving => vec![("kind", text("leaving"))],
        FeedRecord::Closed => vec![("kind", text("closed"))],
    };
    Some(object(fields))
}

/// The text of `outcome`.
const fn outcome_text(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Done => "done",
        Outcome::Abandoned => "abandoned",
    }
}

/// The fields of the record of `notice`.
fn notice_fields(notice: &Notice) -> Option<Vec<(&'static str, Node)>> {
    let kind = ("kind", text("notice"));
    match notice {
        Notice::DraftStep { sequence, number } => {
            step_fields(vec![kind, ("topic", text("draft_step"))], sequence, *number)
        }
        Notice::WorkStep { sequence, number } => {
            step_fields(vec![kind, ("topic", text("work_step"))], sequence, *number)
        }
        Notice::SessionStep { sequence, number } => step_fields(
            vec![kind, ("topic", text("session_step"))],
            sequence,
            *number,
        ),
        Notice::Presence { draft, session, at } => Some(vec![
            kind,
            ("topic", text("presence")),
            ("sequence", text(draft.as_str())),
            ("session", text(session.as_str())),
            ("at", text(at.as_str())),
        ]),
    }
}

/// The list of `layouts`.
fn layout_list(layouts: &[Layout]) -> Option<Node> {
    layouts
        .iter()
        .map(|layout| SafeInteger::new(i64::from(layout.get())).map(Node::Integer))
        .collect::<Option<Vec<Node>>>()
        .map(Node::List)
}

/// The object of a contract read.
fn contract_node(read: &ContractRead) -> Node {
    object(vec![
        ("contract", text(read.contract.as_str())),
        ("version", text(read.version.as_str())),
    ])
}
