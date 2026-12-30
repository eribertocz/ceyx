//! A change summary as a person may receive it (CON-7.5).

use std::collections::BTreeSet;

use ceyx_contracts::document::{Identifier, Node, SafeInteger};
use ceyx_contracts::generated::{
    ChangeSummaryChangesItem as Change, ChangeSummaryChangesItemEffect as Effect,
    ChangeSummaryChangesItemKind as Kind, ChangeSummaryConflictField,
    ChangeSummaryConflictsItem as Conflict, ChangeSummaryCounts, ChangeSummaryCountsByEffect,
    ChangeSummaryCountsByKind, ChangeSummaryDocument, ChangeSummaryField, ChangeSummaryItem,
    ChangeSummaryItemType, ChangeSummarySide, ChangeSummaryValue,
};

use crate::deliver::SummaryVersions;
use crate::derived::Received;
use crate::pointer::Located;
use crate::seen::Seen;

/// The versions of a summary as a person receives them.
struct Versions {
    /// The version the changes lead to, first, then the one they start from, then their base.
    all: Vec<Received>,
}

/// What a person receives of a change of an item.
enum Told {
    /// Its fields, those that are told.
    Fields,
    /// Only that the panel changed.
    Bare,
    /// Nothing.
    Nothing,
}

/// `value` as a node.
fn node_of(value: &ChangeSummaryValue) -> Node {
    match value {
        ChangeSummaryValue::Text(text) => Node::Text(text.clone()),
        ChangeSummaryValue::Integer(integer) => Node::Integer(*integer),
        ChangeSummaryValue::Boolean(boolean) => Node::Boolean(*boolean),
        ChangeSummaryValue::Object(object) => object.as_read.clone(),
        ChangeSummaryValue::List(items) => Node::List(items.iter().map(node_of).collect()),
    }
}

impl Versions {
    /// Whether the item `id` is an emptied panel, goes, or is told by its fields.
    fn told(&self, item: &ChangeSummaryItem) -> Told {
        let Some(id) = &item.id else {
            return Told::Fields;
        };
        let withheld = || self.all.iter().map(|version| &version.withheld);
        if withheld().any(|withheld| withheld.is_gone(id)) {
            Told::Nothing
        } else if withheld().any(|withheld| withheld.emptied.contains(id)) {
            Told::Bare
        } else {
            Told::Fields
        }
    }

    /// The pointer `pointer` as the person receives it: in the newer version, or in the older one
    /// for a field only it has (CON-7.7); `None` in a part they do not receive.
    fn pointer(&self, pointer: &str) -> Option<String> {
        let mut missing = None;
        for version in &self.all {
            match version.locate(pointer) {
                Located::At(pointer) => return Some(pointer),
                Located::Gone => return None,
                Located::Missing(pointer) => missing = missing.or(Some(pointer)),
            }
        }
        missing
    }

    /// Whether `side`, a value of the field `pointer`, tells something the person does not receive.
    /// A value given by its identity cannot be read, so it is not told.
    fn tells(&self, pointer: &str, side: Option<&ChangeSummarySide>) -> bool {
        let name = pointer.rsplit('/').next().unwrap_or_default();
        side.is_some_and(|side| {
            side.value.as_ref().is_none_or(|value| {
                let node = node_of(value);
                self.all.iter().any(|version| version.tells(name, &node))
            })
        })
    }

    /// The fields `fields` as the person receives them, each with its pointer and its two sides, and
    /// whether the change is still told: one that loses every field is told only of a panel.
    fn fields<Field>(
        &self,
        item: &ChangeSummaryItem,
        fields: Option<Vec<Field>>,
        parts: impl Fn(&mut Field) -> (&mut String, [Option<&ChangeSummarySide>; 2]),
    ) -> (Option<Vec<Field>>, bool) {
        let Some(mut fields) = fields.filter(|fields| !fields.is_empty()) else {
            return (None, true);
        };
        fields.retain_mut(|field| {
            let (pointer, sides) = parts(field);
            let received = self.pointer(pointer);
            let silent = sides.into_iter().any(|side| self.tells(pointer, side));
            match received {
                Some(received) if !silent => {
                    *pointer = received;
                    true
                }
                _ => false,
            }
        });
        let is_told = !fields.is_empty() || item.r#type == ChangeSummaryItemType::Panel;
        ((!fields.is_empty()).then_some(fields), is_told)
    }

    /// `change` as the person receives it, if they do.
    fn change(&self, mut change: Change) -> Option<Change> {
        let (fields, is_told) = self.fields(&change.item, change.fields.take(), |field| {
            let ChangeSummaryField {
                pointer,
                before,
                after,
            } = field;
            (pointer, [before.as_ref(), after.as_ref()])
        });
        change.fields = fields;
        is_told.then_some(change)
    }

    /// `conflict` as the person receives it, if they do.
    fn conflict(&self, mut conflict: Conflict) -> Option<Conflict> {
        let (fields, is_told) = self.fields(&conflict.item, conflict.fields.take(), |field| {
            let ChangeSummaryConflictField {
                pointer,
                theirs,
                mine,
            } = field;
            (pointer, [theirs.as_ref(), mine.as_ref()])
        });
        conflict.fields = fields;
        is_told.then_some(conflict)
    }

    /// The changes `changes` as the person receives them: those of an emptied panel are one, in the
    /// place of the first, and it touches what matters most of what they touch.
    fn changes(&self, changes: Vec<Change>) -> Vec<Change> {
        let mut told: Vec<Change> = Vec::new();
        for change in changes {
            match self.told(&change.item) {
                Told::Nothing => {}
                Told::Fields => told.extend(self.change(change)),
                Told::Bare => {
                    let same = |other: &&mut Change| other.item.id == change.item.id;
                    if let Some(first) = told.iter_mut().find(same) {
                        if first.kind != change.kind {
                            first.kind = Kind::Changed;
                        }
                        if rank(change.effect) < rank(first.effect) {
                            first.effect = change.effect;
                        }
                    } else {
                        told.push(Change {
                            fields: None,
                            ..change
                        });
                    }
                }
            }
        }
        told
    }

    /// The conflicts `conflicts` as the person receives them.
    fn conflicts(&self, conflicts: Vec<Conflict>) -> Vec<Conflict> {
        let mut bare: BTreeSet<Identifier> = BTreeSet::new();
        conflicts
            .into_iter()
            .filter_map(|conflict| match self.told(&conflict.item) {
                Told::Nothing => None,
                Told::Fields => self.conflict(conflict),
                Told::Bare => {
                    let is_first = conflict.item.id.clone().is_none_or(|id| bare.insert(id));
                    is_first.then_some(Conflict {
                        fields: None,
                        ..conflict
                    })
                }
            })
            .collect()
    }
}

/// How much an effect matters: the figures first (CON-7.3).
const fn rank(effect: Effect) -> u8 {
    match effect {
        Effect::Figures => 0,
        Effect::Look => 1,
        Effect::Structure => 2,
        Effect::Behavior => 3,
    }
}

/// How many of `changes` `counted` accepts. A summary has at most 5 000 (CON-7.8), so that the count is
/// always an integer of the contracts.
fn count(changes: &[Change], counted: impl Fn(&Change) -> bool) -> Option<SafeInteger> {
    let count = changes.iter().filter(|change| counted(change)).count();
    i64::try_from(count).ok().and_then(SafeInteger::new)
}

/// The counts of `changes`.
fn counts(changes: &[Change]) -> Option<ChangeSummaryCounts> {
    let of_kind = |kind: Kind| count(changes, |change| change.kind == kind);
    let of_effect = |effect: Effect| count(changes, |change| change.effect == effect);
    Some(ChangeSummaryCounts {
        by_kind: ChangeSummaryCountsByKind {
            added: of_kind(Kind::Added)?,
            changed: of_kind(Kind::Changed)?,
            moved: of_kind(Kind::Moved)?,
            removed: of_kind(Kind::Removed)?,
            renamed: of_kind(Kind::Renamed)?,
        },
        by_effect: ChangeSummaryCountsByEffect {
            behavior: of_effect(Effect::Behavior)?,
            figures: of_effect(Effect::Figures)?,
            look: of_effect(Effect::Look)?,
            structure: of_effect(Effect::Structure)?,
        },
    })
}

/// The summary `summary` of `versions` for the person who sees `seen`.
pub(crate) fn deliver_summary(
    seen: &Seen,
    versions: SummaryVersions<'_>,
    mut summary: ChangeSummaryDocument,
) -> ChangeSummaryDocument {
    let all: Vec<Received> = [Some(versions.to), Some(versions.from), versions.base]
        .into_iter()
        .flatten()
        .map(|version| Received::of(version, seen))
        .collect();
    if all.iter().all(Received::is_whole) {
        return summary;
    }
    let versions = Versions { all };
    summary.changes = versions.changes(summary.changes);
    if let Some(counts) = counts(&summary.changes) {
        summary.counts = counts;
    }
    summary.conflicts = summary
        .conflicts
        .map(|conflicts| versions.conflicts(conflicts));
    summary
}
