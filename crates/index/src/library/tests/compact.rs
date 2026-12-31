//! What the index holds in little memory gives back what it was given (STO-5.7): the numbers of
//! the entries that hold a thing, and the state of an entry.

use std::sync::Arc;

use ceyx_contracts::document::{ContractName, Node, SafeInteger, canonical_bytes};
use ceyx_contracts::generated::{
    EntryStateDocument, EntryStateDraft, EntryStateTrash, Instant, StepBody, write_entry_state,
};

use super::super::body::{StoredBody, read_body};
use super::super::packed::PackedEntry;
use super::super::postings::Postings;
use super::super::{LibraryIndex, TextNameForm};
use super::{MemoryStore, Ports, dashboard, entry, entry_body, has_code, identifier};

/// The numbers of `postings`.
fn numbers(postings: &Postings) -> Vec<u32> {
    postings.numbers().collect()
}

#[test]
fn sto_5_7_the_numbers_come_back_in_order_whatever_the_order_they_were_added_in() {
    // Distances of one, two and three bytes, in more than one block.
    let every: Vec<u32> = (0..1_000)
        .map(|number| number * 3 + (number / 100) * 40_000)
        .collect();
    let (mut forward, mut backward, mut mixed) = (
        Postings::default(),
        Postings::default(),
        Postings::default(),
    );
    for number in &every {
        forward.add(*number);
    }
    every.iter().rev().for_each(|number| backward.add(*number));
    let (even, odd): (Vec<u32>, Vec<u32>) = every.iter().partition(|number| *number % 2 == 0);
    even.iter()
        .chain(&odd)
        .for_each(|number| mixed.add(*number));
    for postings in [&mut forward, &mut backward, &mut mixed] {
        postings.add(every[500]);
        assert_eq!(numbers(postings), every);
        assert_eq!(postings.len(), 1_000);
        assert!(postings.bytes() > 1_000);
    }
}

#[test]
fn sto_5_7_a_number_removed_is_gone_and_one_never_added_changes_nothing() {
    let mut postings = Postings::default();
    (0..600).for_each(|number| postings.add(number * 2));
    postings.remove(301);
    postings.remove(9_999);
    assert_eq!(postings.len(), 600);
    (0..600)
        .filter(|number| number % 3 != 0)
        .for_each(|number| postings.remove(number * 2));
    let kept: Vec<u32> = (0..200).map(|number| number * 6).collect();
    assert_eq!(numbers(&postings), kept);
    for number in &kept {
        postings.remove(*number);
    }
    assert!(postings.is_empty());
    assert!(numbers(&postings).is_empty());
}

#[test]
fn sto_5_12_two_lists_of_numbers_have_in_common_what_both_hold() {
    let mut postings = Postings::default();
    (0..2_000).for_each(|number| postings.add(number * 5));
    let mut among: Vec<u32> = (0..12_000).step_by(3).collect();
    postings.retain_in(&mut among);
    let both: Vec<u32> = (0..10_000).step_by(15).collect();
    assert_eq!(among, both);
    let mut none = vec![1, 2, 20_000];
    postings.retain_in(&mut none);
    assert!(none.is_empty());
}

/// `document` packed and given back.
fn given_back(document: &EntryStateDocument) -> EntryStateDocument {
    PackedEntry::pack(document, [0; 32])
        .unwrap()
        .document()
        .unwrap()
}

#[test]
fn sto_5_7_con_54_3_a_state_comes_back_byte_for_byte() {
    let whole = dashboard();
    let mut trashed = whole.clone();
    trashed.trash = Some(EntryStateTrash {
        by: whole.created.by.clone(),
        from: identifier("f_sales"),
        since: whole.changed.clone(),
        until: whole.created.at.clone(),
        with: Some(identifier("f_finance")),
    });
    trashed.first_version.generation = SafeInteger::new(999_999).unwrap();
    let mut restored = whole.clone();
    restored.draft = Some(EntryStateDraft {
        after: SafeInteger::new(999_999_999_999).unwrap(),
        at: whole.changed.clone(),
        by: whole.created.by.clone(),
        content: whole.first_version.clone(),
    });
    let mut empty = entry("d_a", "ñandú 🙂", "f_sales", &[]);
    empty.tags = Some(Vec::new());
    empty.uses = Some(Vec::new());
    empty.published = None;
    empty.endorsed = None;
    let mut least = empty.clone();
    least.tags = None;
    least.uses = None;
    least.search = None;
    for document in [whole, trashed, restored, empty, least] {
        let back = given_back(&document);
        assert_eq!(
            canonical_bytes(&write_entry_state(&back)),
            canonical_bytes(&write_entry_state(&document))
        );
        let packed = PackedEntry::pack(&document, [0; 32]).unwrap();
        assert_eq!(packed.name(), document.name);
        assert_eq!(packed.changed(), document.changed.as_str());
        let mut listed = document;
        listed.search = None;
        let packed = PackedEntry::pack(&listed, [0; 32]).unwrap();
        assert_eq!(packed.document_without_search().unwrap(), listed);
    }
}

#[test]
fn sto_5_7_a_packed_state_cut_anywhere_gives_no_document() {
    let mut whole = dashboard();
    whole.trash = Some(EntryStateTrash {
        by: whole.created.by.clone(),
        from: identifier("f_sales"),
        since: whole.changed.clone(),
        until: whole.created.at.clone(),
        with: Some(identifier("f_finance")),
    });
    let packed = PackedEntry::pack(&whole, [0; 32]).unwrap();
    for length in 0..packed.shape.len() {
        let mut shape = packed.shape.clone();
        shape[length] = u32::MAX - 1;
        let cut = PackedEntry {
            text: packed.text.clone(),
            shape: packed.shape[..length].into(),
            identity: packed.identity,
        };
        let broken = PackedEntry {
            text: packed.text.clone(),
            shape,
            identity: packed.identity,
        };
        assert!(cut.document().is_err(), "{length}");
        // The number of an object that is present is not read.
        let _ = broken.document();
    }
}

#[tokio::test]
async fn sto_5_7_sto_12_6_an_entry_takes_less_than_its_share_of_the_memory() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let texts: Vec<String> = (0..13)
        .map(|number| format!("Invented title of 30 bytes {number:03}"))
        .collect();
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    for number in 0..400 {
        let mut document = entry(&format!("d_{number:03}"), "Sales", "f_sales", &texts);
        document.description = Some(format!("Description {number} of about 200 bytes. ").repeat(6));
        ports
            .state(
                &store,
                &format!("entries/d_{number:03}"),
                None,
                entry_body(&document),
            )
            .await;
    }
    index
        .rebuild(&store, &TextNameForm::new().unwrap())
        .await
        .unwrap();
    // 512 MiB for 100 000 reference items (STO-5.7).
    let share = 512 * 1_024 * 1_024 / 100_000;
    assert!(index.memory_bytes().unwrap() < 400 * share);
}

/// `body`, an entry's, as the index packs it.
fn packed_of(body: StepBody) -> Arc<PackedEntry> {
    let stored = StoredBody::of(body).unwrap();
    Arc::clone(stored.packed().unwrap())
}

#[test]
fn con_48_3_con_1_5_the_identity_of_a_state_is_that_of_its_canonical_bytes() {
    let whole = dashboard();
    let mut empty = entry("d_a", "ñandú 🙂 \"\\ \u{1}", "f_sales", &[]);
    empty.tags = Some(Vec::new());
    empty.uses = Some(Vec::new());
    // An instant is kept as it was written, whatever its fraction (CON-1.12).
    empty.changed = Instant::parse("2026-07-15T09:00:12.123456789Z").unwrap();
    for document in [whole, empty] {
        let packed = packed_of(entry_body(&document));
        let again = canonical_bytes(&write_entry_state(&packed.document().unwrap()));
        assert_eq!(packed.identity, ceyx_crypto::sha256(&again));
        let Node::Object(mut properties) = write_entry_state(&document) else {
            panic!("a state is an object");
        };
        properties.reverse();
        let mut body = entry_body(&document);
        body.as_read = Node::Object(properties);
        assert_eq!(packed_of(body).identity, packed.identity);
    }
}

#[test]
fn con_37_6_a_body_larger_than_a_step_is_damaged() {
    let mut body = entry_body(&dashboard());
    let Node::Object(properties) = &mut body.as_read else {
        panic!("a state is an object");
    };
    properties.retain(|(name, _)| name.starts_with("contract"));
    properties.push(("more".to_owned(), Node::Text("a".repeat(4_990_000))));
    assert!(read_body(body.clone(), ContractName::EntryState).is_ok());
    let Node::Object(properties) = &mut body.as_read else {
        panic!("a state is an object");
    };
    properties.push(("rest".to_owned(), Node::Text("a".repeat(10_000))));
    let larger = read_body(body, ContractName::EntryState);
    assert!(has_code(&larger.unwrap_err(), "CYX_STO_CORRUPT"));
}
