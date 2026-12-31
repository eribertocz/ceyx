//! The name of the file of a definition (EXP-7.11), by the rule of EXP-6.5: the same on every
//! platform.

/// The most characters of the name before its extension (EXP-6.5).
const MOST_CHARACTERS: usize = 120;

/// The names some platforms keep for their devices, whatever their case, besides `COM` and `LPT`
/// followed by a digit.
const DEVICES: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

/// Whether `character` only says which way a text runs.
const fn is_direction_mark(character: char) -> bool {
    matches!(
        character,
        '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
    )
}

/// Whether `name` is one a platform keeps for a device.
fn is_device(name: &str) -> bool {
    let name = name.trim_end().to_uppercase();
    let numbered = ["COM", "LPT"].iter().any(|port| {
        name.strip_prefix(port).is_some_and(|number| {
            matches!(
                number,
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    });
    numbered || DEVICES.contains(&name.as_str())
}

/// `name`, in NFC as every text of the contracts, as the name of a file without its extension
/// (EXP-6.5): letters, digits, space, `-` and `_` stay, control characters and direction marks go,
/// every other character is `_`; a device gets `_` before it; at most 120 characters.
#[must_use]
pub(super) fn file_name(name: &str) -> String {
    let mut kept: String = name
        .chars()
        .filter(|character| !character.is_control() && !is_direction_mark(*character))
        .map(|character| match character {
            ' ' | '-' | '_' => character,
            other if other.is_alphanumeric() => other,
            _ => '_',
        })
        .take(MOST_CHARACTERS)
        .collect();
    if kept.is_empty() || is_device(&kept) {
        kept.insert(0, '_');
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::file_name;

    #[test]
    fn exp_6_5_exp_7_11_a_name_keeps_letters_digits_space_and_two_signs() {
        for (name, expected) in [
            ("Ventas año 2026", "Ventas año 2026"),
            ("売上-1_b", "売上-1_b"),
            ("a/b\\c:d\"e.f", "a_b_c_d_e_f"),
            ("a\u{202e}b\u{200f}c\nd\u{7}", "abcd"),
            ("con", "_con"),
            ("Lpt1", "_Lpt1"),
            ("COM", "COM"),
            ("console", "console"),
            ("\u{202e}", "_"),
        ] {
            assert_eq!(file_name(name), expected, "{name:?}");
        }
        assert_eq!(file_name(&"ñ".repeat(200)).chars().count(), 120);
    }
}
