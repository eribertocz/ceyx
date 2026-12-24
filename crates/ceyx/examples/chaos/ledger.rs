//! What the servers answered, and what the library must therefore hold (PRF-9.3). An act
//! answered "done" is a fact. An act without an answer is a doubt: it left the item as it was or
//! as it asked, never anything between (STO-1.4), and a look at the library settles it.

use std::collections::BTreeMap;

/// The two kinds of items.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum ItemKind {
    /// A folder.
    Folder,
    /// A dashboard.
    Entry,
}

/// What an item is: everything an act changes of it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Shape {
    /// Its kind.
    pub(crate) kind: ItemKind,
    /// Its name.
    pub(crate) name: String,
    /// The folder that holds it, or held it before the trash bin; `None` at the top.
    pub(crate) place: Option<String>,
    /// Its tags.
    pub(crate) tags: Vec<String>,
    /// Whether it is in the trash bin.
    pub(crate) in_trash: bool,
}

/// An item a server shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Item {
    /// Its identifier.
    pub(crate) id: String,
    /// The identity of its state, which the next act is made on.
    pub(crate) identity: String,
    /// What it is.
    pub(crate) shape: Shape,
}

/// An item of the ledger.
#[derive(Clone, Debug)]
struct Held {
    /// The item as last known.
    item: Item,
    /// What the acts without an answer asked it to be. Each was made on the state known, so at
    /// most one of them was done, and none once another act is answered "done" (STO-3.3).
    asked: Vec<Shape>,
    /// Whether a look at the library must settle it before the next act on it.
    in_doubt: bool,
}

/// The ledger.
#[derive(Clone, Debug, Default)]
pub(crate) struct Ledger {
    /// The items answered "done" or seen, by identifier.
    held: BTreeMap<String, Held>,
    /// The items whose creation had no answer, and that no look has found.
    maybe: Vec<Shape>,
}

impl Ledger {
    /// Notes `item`, answered by an act "done": what was asked before is settled.
    pub(crate) fn done(&mut self, item: Item) {
        let held = Held {
            item,
            asked: Vec::new(),
            in_doubt: false,
        };
        self.held.insert(held.item.id.clone(), held);
    }

    /// Notes an act without an answer that asked the item `id` to be `shape`.
    pub(crate) fn unanswered(&mut self, id: &str, shape: Shape) {
        if let Some(held) = self.held.get_mut(id) {
            held.asked.push(shape);
            held.in_doubt = true;
        }
    }

    /// Notes the creation of `shape` without an answer.
    pub(crate) fn unanswered_creation(&mut self, shape: Shape) {
        self.maybe.push(shape);
    }

    /// Whether an act on `id` before the last one had no answer: a `conflict` may then be that
    /// act, done late.
    pub(crate) fn has_unanswered(&self, id: &str) -> bool {
        self.held.get(id).is_some_and(|held| !held.asked.is_empty())
    }

    /// Notes that only a look can tell the state of `id`.
    pub(crate) fn doubt(&mut self, id: &str) {
        if let Some(held) = self.held.get_mut(id) {
            held.in_doubt = true;
        }
    }

    /// The items an act can be made on, by identifier.
    pub(crate) fn settled(&self) -> impl Iterator<Item = &Item> {
        self.held
            .values()
            .filter(|held| !held.in_doubt)
            .map(|held| &held.item)
    }

    /// How many items it holds.
    pub(crate) fn len(&self) -> usize {
        self.held.len()
    }

    /// What is wrong with `shown`, every item one server shows; nothing when it is what the acts
    /// answered allow.
    pub(crate) fn compare(&self, shown: &[Item]) -> Vec<String> {
        let mut problems = Vec::new();
        let by_id: BTreeMap<&str, &Item> =
            shown.iter().map(|item| (item.id.as_str(), item)).collect();
        if by_id.len() != shown.len() {
            problems.push("an item is listed twice".to_owned());
        }
        for (id, held) in &self.held {
            match by_id.get(id.as_str()) {
                None => problems.push(format!("{id} is lost: {:?}", held.item.shape)),
                Some(item) if item.shape == held.item.shape => {}
                Some(item) if held.asked.contains(&item.shape) => {}
                Some(item) => problems.push(format!(
                    "{id} is {:?}, and the acts answered left {:?}",
                    item.shape, held.item.shape
                )),
            }
        }
        let mut maybe = self.maybe.clone();
        for item in shown {
            if self.held.contains_key(&item.id) {
                continue;
            }
            match maybe.iter().position(|shape| *shape == item.shape) {
                Some(place) => {
                    maybe.swap_remove(place);
                }
                None => problems.push(format!(
                    "{} is {:?}, and nobody asked for it",
                    item.id, item.shape
                )),
            }
        }
        problems.extend(names_taken_twice(shown));
        problems
    }

    /// Settles the doubts with `shown`, which [`Ledger::compare`] found right. An act without an
    /// answer that is not seen may still be done later, by a server that has it in course: it is
    /// kept until an act on its item is answered "done".
    pub(crate) fn settle(&mut self, shown: &[Item]) {
        for item in shown {
            if let Some(held) = self.held.get_mut(&item.id) {
                held.in_doubt = false;
                if held.item.identity != item.identity {
                    held.asked.clear();
                }
                held.item = item.clone();
            } else {
                if let Some(place) = self.maybe.iter().position(|shape| *shape == item.shape) {
                    self.maybe.swap_remove(place);
                }
                self.done(item.clone());
            }
        }
    }
}

/// The names two items of one kind have in one folder (CON-16.3, STO-3.13).
fn names_taken_twice(shown: &[Item]) -> Vec<String> {
    let mut places: Vec<_> = shown
        .iter()
        .map(|item| &item.shape)
        .filter(|shape| !shape.in_trash)
        .map(|shape| (shape.kind, &shape.place, &shape.name))
        .collect();
    places.sort_unstable();
    places
        .windows(2)
        .filter(|pair| pair[0] == pair[1])
        .map(|pair| format!("two items have the name {:?} in one folder", pair[0].2))
        .collect()
}
