//! The body of a renewal claim: the instant of the claim (STO-7.2, SGN-5.4). It never leaves
//! its sealed step (STO-7.6).

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::Node;
use ceyx_contracts::generated::StepBody;
use ceyx_index::session::{instant_node, whole_milliseconds};
use ceyx_storage::sequence::{NewStep, StepHolding};

/// The contract of the body of a renewal claim.
const CLAIM_CONTRACT: &str = "ceyx.renewal_claim";

/// The version of the contract.
const VERSION: &str = "1.0.0";

/// The state step of a claim made at `now`, in whole milliseconds, or `None` when the instant
/// is outside the integers a body holds.
pub(super) fn claim_step(now: WallTime) -> Option<NewStep> {
    let fields = vec![
        text("contract", CLAIM_CONTRACT),
        text("contract_version", VERSION),
        ("claimed".to_owned(), instant_node(whole_milliseconds(now))?),
    ];
    Some(NewStep {
        holding: StepHolding::State(StepBody {
            contract: CLAIM_CONTRACT.to_owned(),
            contract_version: VERSION.to_owned(),
            as_read: Node::Object(fields),
        }),
        record_id: None,
        claim: None,
    })
}

/// The field `name` holding the text `value`.
fn text(name: &str, value: &str) -> (String, Node) {
    (name.to_owned(), Node::Text(value.to_owned()))
}
