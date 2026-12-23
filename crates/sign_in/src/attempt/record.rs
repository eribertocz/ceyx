//! What the server keeps of an attempt, in the sealed sequence named by its `state` (SGN-3.2,
//! SGN-3.3, STO-7.6): step 1 holds the attempt; step 2, written once, marks it used.
//!
//! The body is read only by this module: it never leaves the sealed step.

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::{Identifier, Node, SafeInteger};
use ceyx_contracts::generated::StepBody;
use ceyx_storage::sequence::{NewStep, StepHolding};

use super::encoding::hexadecimal;
use super::place::KeptPlace;
use super::values::SecretText;

/// The contract of the body of an attempt.
const ATTEMPT_CONTRACT: &str = "ceyx.sign_in_attempt";

/// The contract of the body that marks an attempt used.
const USED_CONTRACT: &str = "ceyx.sign_in_attempt_used";

/// The version of both contracts.
const VERSION: &str = "1.0.0";

/// Nanoseconds in a millisecond.
const NANOSECONDS_PER_MILLISECOND: i128 = 1_000_000;

/// The attempt the server keeps: the issuer entry it is at, its `nonce`, its PKCE verifier, the SHA-256 of its cookie,
/// the place the person was going to and its expiry.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct AttemptRecord {
    /// The `id` of the issuer entry the attempt is at (REL-5.4): the only thing that says which
    /// issuer an answer is of. `None` in an attempt a server of 0.3.0 kept, which had one issuer.
    pub(super) entry: Option<Identifier>,
    /// The `nonce` (SGN-3.16).
    pub(super) nonce: SecretText,
    /// The PKCE verifier.
    pub(super) verifier: SecretText,
    /// The SHA-256 of the random bits of the attempt's cookie (SGN-3.2).
    pub(super) cookie_digest: [u8; 32],
    /// The place the person was going to (SGN-3.3).
    pub(super) place: KeptPlace,
    /// The wall time it expires at, in whole milliseconds (SGN-3.2).
    pub(super) expires: WallTime,
}

impl AttemptRecord {
    /// The state step that holds the record.
    pub(super) fn step(&self) -> Option<NewStep> {
        let milliseconds = i64::try_from(self.expires.unix_milliseconds()).ok()?;
        let mut fields = vec![
            text("contract", ATTEMPT_CONTRACT),
            text("contract_version", VERSION),
            text("cookie", &hexadecimal(&self.cookie_digest)),
            (
                "expires".to_owned(),
                Node::Integer(SafeInteger::new(milliseconds)?),
            ),
        ];
        fields.extend(self.entry.as_ref().map(|id| text("issuer", id.as_str())));
        fields.extend([
            text("nonce", self.nonce.expose()),
            text("place", self.place.as_str()),
            text("verifier", self.verifier.expose()),
        ]);
        Some(state_step(ATTEMPT_CONTRACT, fields))
    }

    /// The record `body` holds, or `None` when it holds none.
    pub(super) fn read(body: &StepBody) -> Option<Self> {
        let Node::Object(fields) = &body.as_read else {
            return None;
        };
        let field = |name: &str| {
            fields
                .iter()
                .find(|(found, _)| found == name)
                .map(|(_, value)| value)
        };
        let text_of = |name: &str| match field(name) {
            Some(Node::Text(value)) => Some(value.clone()),
            _ => None,
        };
        let Some(Node::Integer(milliseconds)) = field("expires") else {
            return None;
        };
        (body.contract == ATTEMPT_CONTRACT && body.contract_version == VERSION).then_some(())?;
        let entry = match field("issuer") {
            None => None,
            Some(Node::Text(id)) => Some(Identifier::parse(id)?),
            Some(_) => return None,
        };
        Some(Self {
            entry,
            nonce: SecretText::new(text_of("nonce")?),
            verifier: SecretText::new(text_of("verifier")?),
            cookie_digest: digest_of(&text_of("cookie")?)?,
            place: KeptPlace::new(&text_of("place")?)?,
            expires: WallTime::from_unix_nanoseconds(
                i128::from(milliseconds.get()) * NANOSECONDS_PER_MILLISECOND,
            ),
        })
    }
}

/// The state step that marks an attempt used (SGN-3.2).
pub(super) fn used_step() -> NewStep {
    state_step(
        USED_CONTRACT,
        vec![
            text("contract", USED_CONTRACT),
            text("contract_version", VERSION),
        ],
    )
}

/// A state step whose body of contract `contract` holds `fields`.
fn state_step(contract: &str, fields: Vec<(String, Node)>) -> NewStep {
    NewStep {
        holding: StepHolding::State(StepBody {
            contract: contract.to_owned(),
            contract_version: VERSION.to_owned(),
            as_read: Node::Object(fields),
        }),
        record_id: None,
        claim: None,
    }
}

/// The field `name` holding the text `value`.
fn text(name: &str, value: &str) -> (String, Node) {
    (name.to_owned(), Node::Text(value.to_owned()))
}

/// The 32 bytes whose lowercase hexadecimal digits are `digits`.
fn digest_of(digits: &str) -> Option<[u8; 32]> {
    let mut digest = [0; 32];
    if digits.len() != 64 {
        return None;
    }
    for (byte, pair) in digest.iter_mut().zip(digits.as_bytes().chunks_exact(2)) {
        let text = std::str::from_utf8(pair).ok()?;
        *byte = u8::from_str_radix(text, 16).ok()?;
    }
    (hexadecimal(&digest) == digits).then_some(digest)
}
