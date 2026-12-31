//! The content a restored draft keeps (CON-48.6): cleaning never takes away what a state names
//! (STO-11.13).

use ceyx_contracts::document::read_open_json_object;
use ceyx_contracts::generated::StepBody;

use super::{Ports, limits};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{NewStep, SequenceName, StepHolding, WriteOutcome, named_contents};

/// The state of an entry whose draft was restored: its first version `5…5`, its published version
/// `1…1`.
const RESTORED: &str =
    include_str!("../../../../../contracts/examples/ceyx.entry_state/restored_draft.json");

#[tokio::test]
async fn sto_11_13_con_48_6_a_state_names_its_first_version_its_published_one_and_its_draft() {
    let (store, ports) = (FakeStore::default(), Ports::new(1));
    let digest = |digit: &str| digit.repeat(64);
    let content = |generation: u32, digit: &str| {
        let sha256 = digest(digit);
        format!("\"generation\": {generation},\n      \"sha256\": \"{sha256}\"")
    };
    let (before, after) = RESTORED.split_once("\"draft\"").unwrap();
    let after = after.replacen(&content(0, "5"), &content(2, "8"), 1);
    let text = format!("{before}\"draft\"{after}");
    let step = NewStep {
        holding: StepHolding::State(StepBody {
            contract: "ceyx.entry_state".to_owned(),
            contract_version: "1.0.0".to_owned(),
            as_read: read_open_json_object(text.as_bytes(), limits(100_000, 16)).unwrap(),
        }),
        record_id: None,
        claim: None,
    };
    let sequence = SequenceName::new("entries/d_sales_overview").unwrap();
    let written = ports.writer(&store).write(&sequence, None, step).await;
    let WriteOutcome::Written(step) = written.unwrap() else {
        panic!("the step was taken");
    };
    let named: Vec<_> = named_contents(&store, &step)
        .await
        .unwrap()
        .iter()
        .map(|content| {
            let object = content.object_name().unwrap();
            let digits = object.as_str().split('/').nth(1).unwrap().to_owned();
            (digits[..2].to_owned(), content.generation())
        })
        .collect();
    let two = |pair: &str, generation| (pair.to_owned(), generation);
    assert_eq!(named, [two("55", 0), two("11", 0), two("88", 2)]);
}
