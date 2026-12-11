//! The names of sequences and steps (STO-3.5).

use super::{code, number, sequence};
use crate::sequence::{SequenceName, StepNumber};
use crate::store::ObjectName;

#[test]
fn sto_3_5_the_name_of_a_step_has_its_block_and_its_number() {
    let items = sequence("items/a");
    let cases = [
        (1, "items/a/000000000/000000000001"),
        (999, "items/a/000000000/000000000999"),
        (1_000, "items/a/000000001/000000001000"),
        (999_999_999_999, "items/a/999999999/999999999999"),
    ];
    for (step, expected) in cases {
        let object = items.step_object(number(step)).unwrap();
        assert_eq!(object.as_str(), expected);
        assert_eq!(items.step_number_of(&object), Some(number(step)));
    }
}

#[test]
fn sto_3_5_sequence_names_outside_the_form_are_refused_and_489_characters_are_accepted() {
    let long = format!("items/{}", "a".repeat(484));
    assert_eq!(long.len(), 490);
    for text in [
        long.as_str(),
        "content/x",
        "content",
        "proof",
        "proof/x",
        "items/A",
        "items//a",
        "",
    ] {
        let failure = SequenceName::new(text).unwrap_err();
        assert_eq!(code(&failure), "CYX_INTERNAL", "{text}");
    }
    let longest = format!("items/{}", "a".repeat(483));
    assert_eq!(longest.len(), 489);
    assert_eq!(SequenceName::new(&longest).unwrap().as_str(), longest);
    for text in ["contents", "proofs/a", "items/content"] {
        assert!(SequenceName::new(text).is_ok(), "{text}");
    }
}

#[test]
fn sto_3_5_names_under_a_sequence_that_are_not_of_the_form_of_a_step_are_not_its_steps() {
    let items = sequence("items/a");
    for text in [
        "items/a/000000000/1",
        "items/a/notes",
        "items/a2/000000000/000000000001",
        "items/a/000000001/000000000002",
        "items/a/000000000/000000000000",
        "items/a/000000000/000000000001/x",
        "items/a/0000000000/00000000001",
    ] {
        let name = ObjectName::new(text).unwrap();
        assert_eq!(items.step_number_of(&name), None, "{text}");
    }
}

#[test]
fn sto_3_5_a_step_number_is_1_to_999_999_999_999() {
    assert_eq!(StepNumber::new(0), None);
    assert_eq!(StepNumber::new(1_000_000_000_000), None);
    assert_eq!(StepNumber::FIRST.get(), 1);
    assert_eq!(number(999_999_999_999).next(), None);
    assert_eq!(StepNumber::FIRST.previous(), None);
}
