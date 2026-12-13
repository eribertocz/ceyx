//! The return address and the kept place (SGN-3.3).

use crate::attempt::{KeptPlace, ReturnAddress};

#[test]
fn sgn_3_3_the_return_address_is_the_server_address_and_signin_return() {
    for server in ["https://ceyx.example.test", "https://ceyx.example.test/"] {
        assert_eq!(
            ReturnAddress::of_server(server).as_str(),
            "https://ceyx.example.test/signin/return"
        );
    }
}

#[test]
fn sgn_3_3_a_path_inside_ceyx_is_kept() {
    for path in ["/", "/dashboards/sales?tab=2#top", "/a%20b"] {
        assert_eq!(KeptPlace::new(path).unwrap().as_str(), path);
    }
    assert_eq!(KeptPlace::start().as_str(), "/");
    assert!(KeptPlace::new(&format!("/{}", "a".repeat(2_047))).is_some());
}

#[test]
fn sgn_3_3_a_place_outside_ceyx_is_not_kept() {
    let outside = [
        "",
        "dashboards",
        "https://elsewhere.example.test/",
        "//elsewhere.example.test/",
        "/\\elsewhere.example.test",
        "/a b",
        "/a\nb",
        "/é",
    ];
    for place in outside {
        assert!(KeptPlace::new(place).is_none(), "{place:?}");
    }
    assert!(KeptPlace::new(&format!("/{}", "a".repeat(2_048))).is_none());
}

#[test]
fn sgn_3_3_test_case_55_a_place_outside_ceyx_is_kept_as_the_start() {
    let long = format!("/{}", "a".repeat(2_048));
    for asked in ["//other.example/x", "/\\other", long.as_str()] {
        assert_eq!(KeptPlace::asked(asked).as_str(), "/", "{asked}");
    }
    assert_eq!(KeptPlace::asked("/dashboards").as_str(), "/dashboards");
}
