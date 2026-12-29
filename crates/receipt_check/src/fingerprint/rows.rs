//! The sum of the rows of a result, which does not depend on their order.

use ceyx_arrow::ResultColumn;
use ceyx_contracts::document::AccipiterValue;
use ceyx_crypto::DerivationSalt;

use super::encoding::encode;
use super::form::Form;

/// The lanes of the sum `LtHash32`.
const LANES: usize = 1_024;

/// The bytes of the hash of a row: four for each lane.
const ELEMENT_BYTES: usize = LANES * 4;

/// The salt of the hash of a row.
const SALT: &[u8] = b"acc-fp1";

/// The context of the hash of a row.
const INFO: &[u8] = b"acc-fp1 lthash32";

/// The most rows of a result, so that no repeated row is cancelled (Accipiter RCP-3.3a).
const MOST_ROWS: u64 = u32::MAX as u64;

/// The form of the rows of a result: what a worker needs to add some of them up.
#[derive(Debug)]
pub(crate) struct RowsForm {
    /// The form of each column, and whether it may hold a null.
    columns: Vec<(Form, bool)>,
    /// The salt.
    salt: DerivationSalt,
}

impl RowsForm {
    /// The form of the rows of `columns`; `None` when one is of a type Accipiter does not give.
    pub(crate) fn of(columns: &[ResultColumn]) -> Option<Self> {
        let columns = columns
            .iter()
            .map(|column| Some((Form::of(&column.form)?, column.nullable)))
            .collect::<Option<_>>()?;
        Some(Self {
            columns,
            salt: DerivationSalt::new(SALT),
        })
    }

    /// The sum of `rows`; `None` when one is missing or is not of this form.
    pub(crate) fn sum<Row: AsRef<[AccipiterValue]>>(
        &self,
        rows: impl IntoIterator<Item = Option<Row>>,
    ) -> Option<RowSum> {
        let mut sum = RowSum::default();
        let mut encoded = Vec::new();
        let mut hash = vec![0; ELEMENT_BYTES];
        for row in rows {
            encoded.clear();
            self.encode(row?.as_ref(), &mut encoded)?;
            self.salt.derive(&encoded, INFO, &mut hash).ok()?;
            let (lanes, _) = hash.as_chunks::<4>();
            for (lane, bytes) in sum.lanes.iter_mut().zip(lanes) {
                *lane = lane.wrapping_add(u32::from_le_bytes(*bytes));
            }
            sum.rows += 1;
        }
        Some(sum)
    }

    /// Writes the canonical bytes of `row` at the end of `out`: its values in the order of the
    /// columns.
    fn encode(&self, row: &[AccipiterValue], out: &mut Vec<u8>) -> Option<()> {
        if row.len() != self.columns.len() {
            return None;
        }
        for ((form, nullable), value) in self.columns.iter().zip(row) {
            if *value == AccipiterValue::Null && !nullable {
                return None;
            }
            encode(form, value, out)?;
        }
        Some(())
    }
}

/// The sum of the hashes of some rows, and how many they are. It holds nothing of their values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RowSum {
    /// The lanes.
    lanes: Vec<u32>,
    /// The rows.
    rows: u64,
}

impl Default for RowSum {
    fn default() -> Self {
        Self {
            lanes: vec![0; LANES],
            rows: 0,
        }
    }
}

impl RowSum {
    /// Adds the rows of `other`; `None` when they are more than a result has.
    pub(crate) fn add(&mut self, other: &Self) -> Option<()> {
        for (lane, more) in self.lanes.iter_mut().zip(&other.lanes) {
            *lane = lane.wrapping_add(*more);
        }
        self.rows += other.rows;
        (self.rows <= MOST_ROWS).then_some(())
    }

    /// How many rows it is of.
    pub(crate) const fn rows(&self) -> u64 {
        self.rows
    }

    /// The bytes the fingerprint hashes after those of the columns: how many rows, in network order,
    /// and the lanes, each in little-endian order.
    pub(super) fn bytes(&self) -> Vec<u8> {
        let mut bytes = self.rows.to_be_bytes().to_vec();
        bytes.extend(self.lanes.iter().flat_map(|lane| lane.to_le_bytes()));
        bytes
    }
}
