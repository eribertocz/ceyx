//! A pointer into a version never tells that something before it went (PRI-8, CON-1.25).

use super::tree;
use crate::pointer::{Located, locate};

#[test]
fn con_1_25_pri_8_a_position_is_that_of_what_is_received() {
    let stored = tree(
        r#"{"filters":[{"id":"f_1"},{"id":"f_2","label":"City"}],"sets":[["a"],["b"],["a"]],
            "structure":[{"tab":"t_1"},{"tab_group":{"id":"g_1"}}],"a/b":{"c~d":1},"same":[1,2]}"#,
    );
    let received = tree(
        r#"{"filters":[{"id":"f_2","label":"City"}],"sets":[["b"],["a"]],
            "structure":[{"tab_group":{"id":"g_1"}}],"a/b":{"c~d":1},"same":[1,2]}"#,
    );
    let at = |pointer: &str| locate(&stored, &received, pointer);
    let there = |pointer: &str| Located::At(pointer.to_owned());
    assert_eq!(at("/filters/1/label"), there("/filters/0/label"));
    assert_eq!(at("/filters/0"), Located::Gone);
    assert_eq!(at("/sets/1/0"), there("/sets/0/0"));
    assert_eq!(
        at("/structure/1/tab_group"),
        there("/structure/0/tab_group")
    );
    assert_eq!(at("/structure/0"), Located::Gone);
    assert_eq!(at("/a~1b/c~0d"), there("/a~1b/c~0d"));
    assert_eq!(at("/same/1"), there("/same/1"));
    assert_eq!(at(""), there(""));
    let missing = Located::Missing("/filters/0/parent/x".to_owned());
    assert_eq!(at("/filters/1/parent/x"), missing);
}
