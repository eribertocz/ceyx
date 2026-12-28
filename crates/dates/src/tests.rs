//! The forms the calendar is asked with.

use crate::TimeZoneName;

#[test]
fn con_9_12_a_time_zone_name_has_1_to_64_characters() {
    let longest = "z".repeat(64);
    for accepted in ["Europe/Madrid", "Z", longest.as_str()] {
        assert_eq!(TimeZoneName::new(accepted).unwrap().as_str(), accepted);
    }
    assert_eq!(TimeZoneName::new(""), None);
    assert_eq!(TimeZoneName::new(&"z".repeat(65)), None);
}
