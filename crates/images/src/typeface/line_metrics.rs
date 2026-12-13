//! DSG-4.11, step 3: the line metrics of a company typeface against Inter's, and the
//! `size-adjust` that makes them match.

use std::fmt;

use read_fonts::tables::head::Head;
use read_fonts::tables::hhea::Hhea;
use read_fonts::tables::os2::{Os2, SelectionFlags};

use super::NotReadable;

/// Inter's `unitsPerEm` (Inter 4).
const INTER_UNITS_PER_EM: i64 = 2048;

/// Inter's ascender, minus its descender, plus its line gap: 1 984 + 494 + 0 (Inter 4).
const INTER_LINE_HEIGHT: i64 = 2478;

/// The difference above which a `size-adjust` is set: 5 %, as 1 / 20.
const MOST_DIFFERENCE_PARTS: i64 = 20;

/// The `size-adjust` of a company typeface, a percentage with two decimals (DSG-4.11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeAdjust {
    hundredths_of_percent: i64,
}

impl SizeAdjust {
    /// The percentage in hundredths: 8 850 for 88.50 %.
    #[must_use]
    pub const fn hundredths_of_percent(self) -> i64 {
        self.hundredths_of_percent
    }
}

impl fmt::Display for SizeAdjust {
    /// The value as CSS writes it: `88.50%`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let whole = self.hundredths_of_percent / 100;
        let hundredths = self.hundredths_of_percent % 100;
        write!(formatter, "{whole}.{hundredths:02}%")
    }
}

/// The line metrics of a font: `ascender − descender + line gap` over `unitsPerEm`.
pub(super) struct LineMetrics {
    line_height: i64,
    units_per_em: i64,
}

impl LineMetrics {
    /// The line metrics of a font, from `OS/2` when bit 7 of `fsSelection` is set, else from
    /// `hhea`.
    ///
    /// # Errors
    ///
    /// `NotReadable` when `unitsPerEm` or the line height is not above zero.
    pub(super) fn read(
        head: &Head<'_>,
        horizontal: &Hhea<'_>,
        os2: Option<&Os2<'_>>,
    ) -> Result<Self, NotReadable> {
        let (ascender, descender, line_gap) = match os2 {
            Some(os2)
                if os2
                    .fs_selection()
                    .contains(SelectionFlags::USE_TYPO_METRICS) =>
            {
                (
                    os2.s_typo_ascender(),
                    os2.s_typo_descender(),
                    os2.s_typo_line_gap(),
                )
            }
            _ => (
                horizontal.ascender().to_i16(),
                horizontal.descender().to_i16(),
                horizontal.line_gap().to_i16(),
            ),
        };
        let line_height = i64::from(ascender) - i64::from(descender) + i64::from(line_gap);
        let units_per_em = i64::from(head.units_per_em());
        if line_height <= 0 || units_per_em == 0 {
            return Err(NotReadable);
        }
        Ok(Self {
            line_height,
            units_per_em,
        })
    }

    /// The `size-adjust` that matches Inter's line metrics, when the difference is above 5 %:
    /// `Inter / company` as a percentage with two decimals, rounded half to even.
    pub(super) fn size_adjust(&self) -> Option<SizeAdjust> {
        let inter_scaled = INTER_LINE_HEIGHT * self.units_per_em;
        let company_scaled = self.line_height * INTER_UNITS_PER_EM;
        let difference = (company_scaled - inter_scaled).abs();
        if difference * MOST_DIFFERENCE_PARTS <= inter_scaled {
            return None;
        }
        let numerator = inter_scaled * 10_000;
        let quotient = numerator / company_scaled;
        let twice_remainder = 2 * (numerator % company_scaled);
        let rounds_up = twice_remainder > company_scaled
            || (twice_remainder == company_scaled && quotient % 2 == 1);
        Some(SizeAdjust {
            hundredths_of_percent: quotient + i64::from(rounds_up),
        })
    }
}
