//! The text `<integer><unit>` shared by durations and sizes (CFG-1.3).

/// The amount written in `text`, counted in the smallest unit; `units` gives each unit's text
/// and its value in the smallest unit. `None` when `text` is not one integer followed by exactly one unit or the amount
/// does not fit in a `u64`. The integer is `0` or decimal digits without a leading zero.
pub(crate) fn parse_amount(text: &str, units: &[(&str, u64)]) -> Option<u64> {
    let digits_end = text.find(|character: char| !character.is_ascii_digit())?;
    let (digits, unit) = text.split_at(digits_end);
    if digits.is_empty() || (digits.len() > 1 && digits.starts_with('0')) {
        return None;
    }
    let factor = units
        .iter()
        .find(|(name, _)| *name == unit)
        .map(|(_, factor)| *factor)?;
    digits.parse::<u64>().ok()?.checked_mul(factor)
}
