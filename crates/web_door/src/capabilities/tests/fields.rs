//! The fields of `ceyx.capabilities` of 0.3.0 for each role: `may`, `administration` and
//! `contracts` (CON-12.4, CON-12.12).

use super::*;

/// The names of `may` of `role` in 0.3.0 (CON-12.12, ROL-2.5).
pub(super) fn may_of_0_3_0(role: Role) -> Vec<&'static str> {
    let reader = ["own_activity", "view", "favorites"];
    let author = [
        "create",
        "organize",
        "delete",
        "endorse",
        "folders",
        "grant",
        "personal_folder",
    ];
    let administrator = ["library_admin", "activity", "people", "operate"];
    match role {
        Role::Reader => reader.to_vec(),
        Role::Author => [reader.as_slice(), &author].concat(),
        Role::Administrator => [reader.as_slice(), &author, &administrator].concat(),
    }
}

/// The contracts the door sends or receives (CON-12.12, CON-27): the 19 of 0.3.0, and those of an
/// opening and its calls from 0.5.0.
const CONTRACTS: [&str; 23] = [
    "ceyx.access_preview",
    "ceyx.activity_record",
    "ceyx.activity_verification",
    "ceyx.admin_person",
    "ceyx.admin_personal_folder",
    "ceyx.capabilities",
    "ceyx.design_tokens",
    "ceyx.entry",
    "ceyx.error",
    "ceyx.event",
    "ceyx.folder",
    "ceyx.health",
    "ceyx.installation",
    "ceyx.library_request",
    "ceyx.opening",
    "ceyx.page",
    "ceyx.panel_request",
    "ceyx.panel_result",
    "ceyx.person",
    "ceyx.person_change",
    "ceyx.sessions",
    "ceyx.sign_out",
    "ceyx.view_state",
];

/// `example` with the fields of 0.3.0 for `role`: `may`, `administration` and `contracts`
/// (CON-12.12).
pub(super) fn as_of_0_3_0(mut example: CapabilitiesDocument, role: Role) -> CapabilitiesDocument {
    example.may = may_of_0_3_0(role)
        .into_iter()
        .map(|name| CapabilitiesMayItem::from_text(name).unwrap())
        .collect();
    example.administration = (role == Role::Administrator).then(|| {
        ["folders", "people", "library", "activity", "health"]
            .into_iter()
            .map(|name| CapabilitiesAdministrationItem::from_text(name).unwrap())
            .collect()
    });
    example.contracts = CONTRACTS
        .into_iter()
        .map(|name| CapabilitiesContractEntry {
            contract: CapabilitiesContractEntryContract::from_text(name).unwrap(),
            major: SafeInteger::new(1).unwrap(),
            stops: None,
        })
        .collect();
    example
}

#[test]
fn con_12_4_what_the_document_lists_is_exactly_what_the_server_of_0_3_0_accepts() {
    let now = example_clock().wall_time();
    for role in Role::ALL {
        let document = read_strictly(&expected("", role, now).bytes);
        let names: Vec<&str> = document.may.iter().map(|item| item.as_str()).collect();
        assert_eq!(names, may_of_0_3_0(role), "{role:?}");
        for name in names {
            let action = ceyx_roles::Action::from_name(name).unwrap();
            assert!(action.exists() && action.allowed_to(role), "{name}");
        }
        assert!(document.panel_types.is_empty());
        assert!(document.operators.is_empty());
        assert!(document.commands.is_empty());
        assert!(document.export_formats.is_empty());
        assert!(document.link_hosts.is_empty());
        assert!(document.limits.contracts.is_empty());
        assert!(document.limits.r#use.is_empty());
        assert!(document.limits.accipiter.is_empty());
        assert!(document.accipiter.functions.is_empty());
    }
}

#[test]
fn con_12_9_a_document_over_its_limits_is_never_written() {
    assert_eq!(
        (MOST_BYTES, MOST_COMMANDS, MOST_PANEL_TYPES),
        (1_048_576, 200, 100)
    );
    let instant = ceyx_contracts::generated::Instant::parse("2026-12-14T10:05:00.000Z").unwrap();
    let document =
        capabilities_document(&values(""), Role::Author, ContractMajor::One, instant).unwrap();
    let with = |change: &dyn Fn(&mut CapabilitiesDocument)| {
        let mut changed = document.clone();
        change(&mut changed);
        capabilities_bytes(&changed)
    };
    assert!(with(&|document| document.commands = vec!["c".to_owned(); 200]).is_ok());
    assert!(with(&|document| document.panel_types = vec!["t".to_owned(); 100]).is_ok());
    let internal = Err(Failure::internal());
    assert_eq!(
        with(&|document| document.commands = vec!["c".to_owned(); 201]),
        internal
    );
    assert_eq!(
        with(&|document| document.panel_types = vec!["t".to_owned(); 101]),
        internal
    );
    let large = "a".repeat(MOST_BYTES);
    assert_eq!(
        with(&|document| document.typefaces = vec![large.clone()]),
        internal
    );
}

#[test]
fn con_12_12_the_document_of_0_3_0_holds_may_administration_and_contracts_of_each_role() {
    let now = example_clock().wall_time();
    let mut example = read_strictly(AUTHOR_EXAMPLE.as_bytes());
    assert_eq!(example.ceyx_version, "0.2.0");
    example.ceyx_version = ceyx_http_server::CURRENT_VERSION.to_string();
    assert_eq!(example.accipiter.version, "0.0.0");
    for (role, written) in [
        (Role::Reader, CapabilitiesRole::Reader),
        (Role::Author, CapabilitiesRole::Author),
        (Role::Administrator, CapabilitiesRole::Administrator),
    ] {
        let held = expected(EXAMPLE_LANGUAGE, role, now);
        let ours = read_strictly(&held.bytes);
        assert_eq!(ours.keep_until.as_str(), "2026-12-14T10:05:00.000Z");
        example.role = written;
        example.keep_until = ours.keep_until.clone();
        let wanted = as_of_0_3_0(example.clone(), role);
        assert_eq!(canonical_bytes(&write_capabilities(&wanted)), held.bytes);
    }
}
