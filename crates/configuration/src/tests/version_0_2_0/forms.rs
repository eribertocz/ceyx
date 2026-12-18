//! The forms of values that 0.2.0 brings (CFG-1.7): listening address, network, group,
//! text, color, locale, and the lists of a closed set, of roles and of paths.

use super::{changed, file, one, places, read_0_2_0};

/// Whether the minimal file with `changes` is valid.
fn accepted(changes: &[(&'static str, &str)]) -> bool {
    read_0_2_0(&file(changes)).is_ok()
}

#[test]
fn cfg_2_10_cfg_1_7_test_case_9f_a_listening_address_is_an_ip_address_and_a_port() {
    let listen = |written: &str| format!("listen = \"{written}\"");
    assert_eq!(
        changed(&[("server", &listen("ceyx.example.com:443"))]),
        one("/server/listen", &["1", "65535"])
    );
    assert_eq!(
        places(&[("server", &listen("[::1]:0"))]),
        ["/server/listen"]
    );
    assert!(accepted(&[("server", &listen("[::1]:8443"))]));
    for refused in [
        "127.0.0.1",
        "127.0.0.1:65536",
        "127.0.0.1:",
        "::1:8443",
        "[::1]8443",
        "127.0.0.1:+80",
        "127.0.0.1:080",
        "256.0.0.1:80",
    ] {
        assert_eq!(
            places(&[("server", &listen(refused))]),
            ["/server/listen"],
            "{refused}"
        );
    }
    for valid in ["0.0.0.0:443", "192.0.2.7:65535", "[2001:db8::1]:1"] {
        assert!(accepted(&[("server", &listen(valid))]), "{valid}");
    }
}

#[test]
fn cfg_2_3_cfg_1_7_test_case_9k_each_trusted_proxy_is_a_network_never_a_name() {
    let proxies = "trusted_proxies = [\"10.0.0.1/8\", \"proxy.example.com\", \"10.0.0.0/8\"]";
    let expected = [
        ("/server/trusted_proxies/0".to_owned(), Vec::new()),
        ("/server/trusted_proxies/1".to_owned(), Vec::new()),
    ];
    assert_eq!(changed(&[("server", proxies)]), expected);
    let valid = "trusted_proxies = [\"192.0.2.0/24\", \"2001:db8::/32\", \"192.0.2.7\", \"::1\", \"0.0.0.0/0\", \"::/0\", \"192.0.2.7/32\"]";
    assert!(accepted(&[("server", valid)]));
    for refused in [
        "192.0.2.0/33",
        "2001:db8::/129",
        "192.0.2.0/024",
        "192.0.2.0/",
        "2001:db8::1/64",
    ] {
        let written = format!("trusted_proxies = [\"{refused}\"]");
        assert_eq!(
            places(&[("server", &written)]),
            ["/server/trusted_proxies/0"],
            "{refused}"
        );
    }
}

#[test]
fn cfg_2_3_at_most_32_trusted_proxies() {
    let list = |count: usize| {
        let items = vec!["\"192.0.2.1\""; count].join(", ");
        format!("trusted_proxies = [{items}]")
    };
    assert!(accepted(&[("server", &list(32))]));
    assert_eq!(
        changed(&[("server", &list(33))]),
        one("/server/trusted_proxies", &["32"])
    );
}

#[test]
fn cfg_3_3_cfg_1_7_test_case_9l_algorithms_are_a_non_empty_subset_without_repetition() {
    let four = ["RS256", "PS256", "ES256", "EdDSA"];
    assert_eq!(
        changed(&[("identity", "algorithms = [\"RS256\", \"RS256\"]")]),
        one("/identity/algorithms/1", &four)
    );
    assert_eq!(
        changed(&[("identity", "algorithms = []")]),
        one("/identity/algorithms", &four)
    );
    assert!(accepted(&[(
        "identity",
        "algorithms = [\"EdDSA\", \"RS256\"]"
    )]));
}

#[test]
fn sgn_2_1_a_symmetric_or_absent_algorithm_is_refused() {
    for refused in ["HS256", "none", ""] {
        let written = format!("algorithms = [\"ES256\", \"{refused}\"]");
        assert_eq!(
            places(&[("identity", &written)]),
            ["/identity/algorithms/1"],
            "{refused}"
        );
    }
}

#[test]
fn cfg_3_7_cfg_1_7_sgn_2_1_test_case_9m_a_role_is_given_to_at_least_one_group() {
    assert_eq!(
        changed(&[("roles", "authors = []")]),
        one("/roles/authors", &[])
    );
    assert_eq!(
        changed(&[("roles", "readers = [\"\", \"Sales\"]")]),
        one("/roles/readers/0", &["1", "256"])
    );
    assert!(accepted(&[]));
    assert!(accepted(&[(
        "roles",
        "administrators = [\"Sales\", \"Sales\", \"/ceyx/admins\"]"
    )]));
    let long = format!("authors = [\"{}\"]", "g".repeat(257));
    assert_eq!(places(&[("roles", &long)]), ["/roles/authors/0"]);
}

#[test]
fn cfg_3_7_at_most_1000_groups_in_each_role() {
    let list = |count: usize| {
        let items = vec!["\"Sales\""; count].join(", ");
        format!("readers = [{items}]")
    };
    assert!(accepted(&[("roles", &list(1_000))]));
    assert_eq!(
        changed(&[("roles", &list(1_001))]),
        one("/roles/readers", &["1000"])
    );
}

#[test]
fn cfg_9_2_cfg_9_3_cfg_1_7_test_case_9n_locale_color_and_typeface_are_refused_at_each_key() {
    let locales = [
        "es-ES", "es-MX", "es-AR", "es-BO", "es-CL", "es-CO", "es-PE", "es-US", "en-US", "en-GB",
    ];
    assert_eq!(
        changed(&[("language", "locale = \"es-UY\"")]),
        one("/language/locale", &locales)
    );
    assert_eq!(
        changed(&[("brand", "color = \"#1A73E8\"")]),
        one("/brand/color", &[])
    );
    let one_path = format!("typeface = [{}]", super::absolute("fonts/a.woff2"));
    assert_eq!(places(&[("brand", &one_path)]), ["/brand/typeface"]);
}

#[test]
fn cfg_9_3_the_brand_takes_a_text_two_paths_a_color_and_two_to_four_typeface_files() {
    let path = |name: &str| super::absolute(name);
    let typeface = |count: usize| {
        let items: Vec<String> = (0..count)
            .map(|index| path(&format!("fonts/{index}.woff2")))
            .collect();
        format!("typeface = [{}]", items.join(", "))
    };
    let brand = [
        ("brand", "name = \"Example\"".to_owned()),
        ("brand", format!("logo_light = {}", path("brand/light.png"))),
        ("brand", format!("logo_dark = {}", path("brand/dark.png"))),
        ("brand", "color = \"#1a73e8\"".to_owned()),
        ("brand", typeface(4)),
    ];
    let changes: Vec<(&'static str, &str)> = brand
        .iter()
        .map(|(table, line)| (*table, line.as_str()))
        .collect();
    assert!(accepted(&changes));
    assert_eq!(places(&[("brand", &typeface(5))]), ["/brand/typeface"]);
    assert_eq!(
        places(&[("brand", "logo_light = \"brand.png\"")]),
        ["/brand/logo_light"]
    );
    assert_eq!(
        places(&[("brand", &format!("name = \"{}\"", "n".repeat(65)))]),
        ["/brand/name"]
    );
    for refused in ["1a73e8", "#1a73e", "#1a73e8f", "#1a73eg"] {
        assert_eq!(
            places(&[("brand", &format!("color = \"{refused}\""))]),
            ["/brand/color"]
        );
    }
}

#[test]
fn cfg_9_1_the_language_is_one_of_dsg_9() {
    assert_eq!(
        changed(&[("language", "default = \"fr\"")]),
        one("/language/default", &["es", "en"])
    );
    assert!(accepted(&[
        ("language", "default = \"en\""),
        ("language", "locale = \"en-GB\"")
    ]));
}

#[test]
fn cfg_9_5_sgn_2_1_the_help_address_and_the_issuer_are_https() {
    assert_eq!(
        changed(&[("help", "address = \"http://help.example.com\"")]),
        one("/help/address", &["https"])
    );
    assert!(accepted(&[(
        "help",
        "address = \"https://help.example.com\""
    )]));
    assert_eq!(
        changed(&[("identity", "issuer = \"http://id.example.com\"")]),
        one("/identity/issuer", &["https"])
    );
}

#[test]
fn cfg_3_1_cfg_1_7_test_case_9o_the_issuer_may_have_a_path() {
    assert!(accepted(&[(
        "identity",
        "issuer = \"https://id.example.com/realms/ceyx\""
    )]));
    assert_eq!(
        changed(&[(
            "identity",
            "issuer = \"https://id.example.com/realms/ceyx?x=1\""
        )]),
        one("/identity/issuer", &["https"])
    );
    assert_eq!(
        changed(&[("identity", "issuer = \"http://id.example.com\"")]),
        one("/identity/issuer", &["https"])
    );
}
