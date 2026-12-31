//! The name of a call.

use crate::CallName;

#[test]
fn con_32_1_the_name_of_a_call_has_1_to_64_characters() {
    let longest = "c".repeat(64);
    for accepted in ["1", longest.as_str()] {
        assert_eq!(CallName::new(accepted).unwrap().as_str(), accepted);
    }
    assert_eq!(CallName::new(""), None);
    assert_eq!(CallName::new(&"c".repeat(65)), None);
}
