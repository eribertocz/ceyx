//! The name of an imported draft when its own is taken in the folder: the name followed by a
//! space and a number from 2 in parentheses (EXP-7.9).

/// The most code points of a name (CON-16.10).
const MOST_NAME: usize = 200;

/// The name of try `number` for `name`: `name` itself for 1, else `name (number)`, the name cut
/// so that the whole stays within 200 code points (CON-16.10).
#[must_use]
pub(super) fn numbered(name: &str, number: u32) -> String {
    if number <= 1 {
        return name.to_owned();
    }
    let suffix = format!(" ({number})");
    let kept: String = name
        .chars()
        .take(MOST_NAME.saturating_sub(suffix.chars().count()))
        .collect();
    format!("{kept}{suffix}")
}

#[cfg(test)]
mod tests {
    use super::numbered;

    #[test]
    fn exp_7_9_a_taken_name_takes_the_next_number_from_2() {
        assert_eq!(numbered("Sales", 1), "Sales");
        assert_eq!(numbered("Sales", 2), "Sales (2)");
        assert_eq!(numbered("Sales", 10), "Sales (10)");
        let long = "a".repeat(200);
        assert_eq!(numbered(&long, 2).chars().count(), 200);
        assert!(numbered(&long, 2).ends_with(" (2)"));
    }
}
