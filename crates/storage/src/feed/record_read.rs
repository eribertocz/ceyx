//! A record of a `ceyx.feed_records` read strictly, typed (STO-5.15, CON-39.2).

use ceyx_contracts::document::{ContractName, Node};
use ceyx_contracts::generated::{Identity, Instant};

use super::record::{ContractRead, FeedRecord, Layout, Notice, Outcome, Version};
use crate::sequence::{SequenceName, StepNumber};

/// The fields of an object.
type Fields = [(String, Node)];

/// The record `node` holds, a record the schema of `ceyx.feed_records` accepted, or `None` when
/// a value is outside its type: a sequence that is not a sequence name (STO-3.5), for one.
pub(super) fn record_of(node: &Node) -> Option<FeedRecord> {
    let Node::Object(fields) = node else {
        return None;
    };
    match text_of(fields, "kind")? {
        "announcement" => Some(FeedRecord::Announcement {
            sequence: sequence_of(fields, "sequence")?,
            number: number_of(fields)?,
        }),
        "done" => Some(FeedRecord::Done {
            sequence: sequence_of(fields, "sequence")?,
            number: number_of(fields)?,
            outcome: match text_of(fields, "outcome")? {
                "done" => Outcome::Done,
                "abandoned" => Outcome::Abandoned,
                _ => return None,
            },
        }),
        "notice" => notice_of(fields).map(FeedRecord::Notice),
        "alive" => alive_of(fields),
        "leaving" => Some(FeedRecord::Leaving),
        "closed" => Some(FeedRecord::Closed),
        _ => None,
    }
}

/// The notice of a record of kind `notice`.
fn notice_of(fields: &Fields) -> Option<Notice> {
    match text_of(fields, "topic")? {
        "draft_step" => Some(Notice::DraftStep {
            sequence: sequence_of(fields, "sequence")?,
            number: number_of(fields)?,
        }),
        "work_step" => Some(Notice::WorkStep {
            sequence: sequence_of(fields, "sequence")?,
            number: number_of(fields)?,
        }),
        "session_step" => Some(Notice::SessionStep {
            sequence: sequence_of(fields, "sequence")?,
            number: number_of(fields)?,
        }),
        "presence" => Some(Notice::Presence {
            draft: sequence_of(fields, "sequence")?,
            session: Identity::parse(text_of(fields, "session")?)?,
            at: Instant::parse(text_of(fields, "at")?)?,
        }),
        _ => None,
    }
}

/// The sign of life of a record of kind `alive`.
fn alive_of(fields: &Fields) -> Option<FeedRecord> {
    let Node::List(layouts) = field(fields, "layouts")? else {
        return None;
    };
    let Node::List(contracts) = field(fields, "contracts")? else {
        return None;
    };
    Some(FeedRecord::Alive {
        version: Version::parse(text_of(fields, "version")?)?,
        layouts: layouts.iter().map(layout_of).collect::<Option<_>>()?,
        contracts: contracts.iter().map(contract_of).collect::<Option<_>>()?,
        configuration: Identity::parse(text_of(fields, "configuration")?)?,
    })
}

/// The layout `node` holds.
fn layout_of(node: &Node) -> Option<Layout> {
    let Node::Integer(integer) = node else {
        return None;
    };
    Layout::new(u16::try_from(integer.get()).ok()?)
}

/// The contract read `node` holds.
fn contract_of(node: &Node) -> Option<ContractRead> {
    let Node::Object(fields) = node else {
        return None;
    };
    Some(ContractRead {
        contract: ContractName::from_name(text_of(fields, "contract")?)?,
        version: Version::parse(text_of(fields, "version")?)?,
    })
}

/// The value of the field `name`.
fn field<'a>(fields: &'a Fields, name: &str) -> Option<&'a Node> {
    fields
        .iter()
        .find_map(|(field, node)| (field == name).then_some(node))
}

/// The text of the field `name`.
fn text_of<'a>(fields: &'a Fields, name: &str) -> Option<&'a str> {
    match field(fields, name)? {
        Node::Text(text) => Some(text),
        _ => None,
    }
}

/// The sequence name of the field `name`.
fn sequence_of(fields: &Fields, name: &str) -> Option<SequenceName> {
    SequenceName::new(text_of(fields, name)?).ok()
}

/// The step number of the field `number`.
fn number_of(fields: &Fields) -> Option<StepNumber> {
    let Node::Integer(integer) = field(fields, "number")? else {
        return None;
    };
    StepNumber::new(u64::try_from(integer.get()).ok()?)
}
