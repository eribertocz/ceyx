//! The parts of the answer of one panel, put together query by query.

use std::collections::HashSet;

use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{PanelResultItem, PanelResultReceiptRole};

use crate::model::Item;
use crate::plan::{
    CalculationAsked, ColumnUsed, Pairing, PartNotAsked, PartPosition, PlannedColumn,
};
use crate::query::{Selected, WideQuery};

/// The name of the comparisons as a place of a card (CON-10.19).
pub(crate) const COMPARISONS: &str = "comparisons";

/// A part whose query is not written yet.
#[derive(Clone, Debug)]
pub(crate) struct Part<'a> {
    /// Its query.
    pub(crate) query: WideQuery<'a>,
    /// Its role.
    pub(crate) role: PanelResultReceiptRole,
    /// The columns of its result.
    pub(crate) columns: Vec<PlannedColumn>,
    /// The most rows of a part that has to be whole.
    pub(crate) most_rows: Option<usize>,
    /// Whether its result is small by something its query does not say (CON-10.2).
    pub(crate) is_small: bool,
}

/// What an answer is made of.
#[derive(Clone, Debug, Default)]
pub(crate) struct Assembly<'a> {
    /// The parts, that of the value first.
    pub(crate) parts: Vec<Part<'a>>,
    /// The parts that cannot be asked.
    pub(crate) not_asked: Vec<PartNotAsked>,
    /// The calculations.
    pub(crate) calculations: Vec<CalculationAsked>,
    /// The names given to a column or to a calculation.
    names: HashSet<String>,
}

/// The item at `position` of `place`, as an answer names it.
///
/// # Errors
///
/// `CYX_INTERNAL` when the position is not one of a contract: no place has so many items.
pub(crate) fn item_at(place: &str, position: usize) -> Result<PanelResultItem, Failure> {
    let position = i64::try_from(position).ok().and_then(SafeInteger::new);
    Ok(PanelResultItem {
        place: place.to_owned(),
        position: position.ok_or_else(Failure::internal)?,
    })
}

impl<'a> Assembly<'a> {
    /// `name`, or the first of `name_1`, `name_2`… that nothing of the answer has (CON-10.19).
    pub(crate) fn unique(&mut self, name: &str) -> String {
        let mut unique = name.to_owned();
        let mut count = 0;
        while !self.names.insert(unique.clone()) {
            count += 1;
            unique = format!("{name}_{count}");
        }
        unique
    }

    /// Adds the part that `query` answers with the role `role`.
    ///
    /// # Errors
    ///
    /// As [`item_at`].
    pub(crate) fn add(
        &mut self,
        query: WideQuery<'a>,
        role: PanelResultReceiptRole,
        most_rows: Option<usize>,
    ) -> Result<PartPosition, Failure> {
        let names = query.output_names();
        let columns = query
            .outputs()
            .zip(names)
            .map(|(selected, output)| {
                Ok(PlannedColumn {
                    name: self.unique(&output),
                    output,
                    item: item_at(selected.place, selected.position)?,
                    label: selected.item.label().to_owned(),
                    unit: selected.item.unit().map(str::to_owned),
                })
            })
            .collect::<Result<_, Failure>>()?;
        self.parts.push(Part {
            query,
            role,
            columns,
            most_rows,
            is_small: false,
        });
        Ok(PartPosition(self.parts.len() - 1))
    }

    /// Adds the part that asks the query of `part` in the session of the moment to compare with: it
    /// has the same columns, by the same names (CON-10.12).
    pub(crate) fn add_then(&mut self, part: PartPosition) -> Option<PartPosition> {
        let then = Part {
            role: PanelResultReceiptRole::Then,
            ..self.parts.get(part.0)?.clone()
        };
        self.parts.push(then);
        Some(PartPosition(self.parts.len() - 1))
    }

    /// Says that the comparison with another period at `position` cannot be asked: no range of dates
    /// is in force (CHT-4.8).
    ///
    /// # Errors
    ///
    /// As [`item_at`].
    pub(crate) fn has_no_range(&mut self, position: usize) -> Result<(), Failure> {
        self.not_asked.push(PartNotAsked {
            role: PanelResultReceiptRole::Comparison,
            item: item_at(COMPARISONS, position)?,
            failure: Failure::new(ErrorCode::CHT_COMPARISON_NO_RANGE),
        });
        Ok(())
    }

    /// The column and the item of the output at `output` of `part`.
    pub(crate) fn column(
        &self,
        part: PartPosition,
        output: usize,
    ) -> Option<(ColumnUsed, &Selected<'a>)> {
        let part = self.parts.get(part.0)?;
        let column = part.columns.get(output)?;
        let used = ColumnUsed {
            output: column.output.clone(),
            name: column.name.clone(),
        };
        Some((used, part.query.outputs().nth(output)?))
    }

    /// The position of the output of `part` that answers the item at `position` of `place`.
    pub(crate) fn output_of(
        &self,
        part: PartPosition,
        place: &str,
        position: usize,
    ) -> Option<usize> {
        let mut outputs = self.parts.get(part.0)?.query.outputs();
        outputs.position(|output| output.place == place && output.position == position)
    }

    /// The pairing of the rows of `part` with those of a query with the same fields, but for the
    /// field `apart`, whose periods are not the same in both.
    pub(crate) fn pairing(&self, part: PartPosition, apart: Option<Item<'_>>) -> Pairing {
        let part = self.parts.get(part.0);
        let fields = part
            .into_iter()
            .flat_map(|part| part.query.fields.iter().zip(&part.columns));
        let members = fields.filter(|(field, _)| Some(field.item) != apart);
        Pairing {
            members: members.map(|(_, column)| column.output.clone()).collect(),
            periods: None,
        }
    }
}
