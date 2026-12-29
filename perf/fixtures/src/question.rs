//! A query of a fixture, the panel that needs it and the result it has.

use std::sync::Arc;

use serde_json::Value;

use crate::built::{BuildFailure, Built};
use crate::column::Column;
use crate::query::{Query, canonical};
use crate::rows::{ChangedFirstRow, Rows};

/// A query of a fixture and its result.
#[derive(Clone)]
pub struct Question {
    /// The panel that needs it and what for, as `p_kpi_1/value`: how a case names it.
    pub name: String,
    /// The query, as the member `query` of `accipiter.request` holds it.
    pub query: Value,
    /// The columns of its result.
    pub columns: Vec<Column>,
    /// The rows of its result.
    pub rows: Arc<dyn Rows>,
}

impl Question {
    /// The question `name` that asks `query`, answered by `columns` and `rows`.
    pub(crate) fn new(
        name: String,
        query: &Query,
        columns: Vec<Column>,
        rows: Arc<dyn Rows>,
    ) -> Self {
        Self {
            name,
            query: query.document(),
            columns,
            rows,
        }
    }

    /// The canonical form of the query, by which its result is found.
    #[must_use]
    pub fn key(&self) -> String {
        canonical(&self.query)
    }

    /// Builds the result, its fingerprint included.
    ///
    /// # Errors
    ///
    /// [`BuildFailure`] when a library refuses.
    pub fn built(&self) -> Result<Built, BuildFailure> {
        Built::of(&self.columns, &*self.rows)
    }

    /// Builds the bytes of the result with one value that is not its own, and the fingerprint
    /// `signed`, which is that of the true one: a result its receipt does not sign (RCT-2).
    ///
    /// # Errors
    ///
    /// [`BuildFailure`] when the Arrow library refuses, or the result has no value to change.
    pub fn built_with_a_changed_value(&self, signed: &str) -> Result<Built, BuildFailure> {
        let last = self.columns.last().filter(|_| self.rows.count() > 0);
        let changed = ChangedFirstRow {
            rows: &*self.rows,
            last: last.ok_or(BuildFailure::NothingToChange)?.logical_type,
        };
        Ok(Built {
            fingerprint: signed.to_owned(),
            ..Built::without_fingerprint(&self.columns, &changed)?
        })
    }
}
