//! The document `ceyx.capabilities` of 0.5.0 for a role (CON-12.5, CON-12.12), in canonical
//! form within the limits of the document (CON-12.9): `may` holds the actions of this version
//! the role allows, an administrator receives the areas of Administration of 0.3.0, and
//! `contracts` names every contract the HTTP door sends or receives.

use std::collections::BTreeMap;

use ceyx_contracts::document::{SafeInteger, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    CapabilitiesAccipiter, CapabilitiesAdministrationItem, CapabilitiesContract,
    CapabilitiesContractEntry, CapabilitiesContractEntryContract, CapabilitiesDesignDefaults,
    CapabilitiesDocument, CapabilitiesLanguages, CapabilitiesLanguagesInterfaceItem,
    CapabilitiesLimits, CapabilitiesMayItem, CapabilitiesPanelTypesItem, CapabilitiesRole,
    CapabilitiesThemesItem, Instant, Language, write_capabilities,
};
use ceyx_http_server::{CURRENT_VERSION, ContractMajor};
use ceyx_roles::{Action, Role};

use super::values::CapabilitiesValues;
use crate::contract_version::document_version;

/// The most bytes of the document (CON-12.9).
pub(super) const MOST_BYTES: usize = 1_048_576;
/// The most commands of the document (CON-12.9).
pub(super) const MOST_COMMANDS: usize = 200;
/// The most panel types of the document (CON-12.9).
pub(super) const MOST_PANEL_TYPES: usize = 100;

/// The contracts the HTTP door of 0.5.0 sends or receives (CON-27), in the order of their names;
/// never a stored form (CON-48 to CON-61). Each enters with the first route that carries it
/// (CON-12.12).
pub(super) const SERVED_CONTRACTS: [CapabilitiesContractEntryContract; 22] = [
    CapabilitiesContractEntryContract::CeyxAccessPreview,
    CapabilitiesContractEntryContract::CeyxActivityRecord,
    CapabilitiesContractEntryContract::CeyxActivityVerification,
    CapabilitiesContractEntryContract::CeyxAdminPerson,
    CapabilitiesContractEntryContract::CeyxAdminPersonalFolder,
    CapabilitiesContractEntryContract::CeyxCapabilities,
    CapabilitiesContractEntryContract::CeyxCheckReport,
    CapabilitiesContractEntryContract::CeyxDashboard,
    CapabilitiesContractEntryContract::CeyxDesignTokens,
    CapabilitiesContractEntryContract::CeyxEntry,
    CapabilitiesContractEntryContract::CeyxEntryVersion,
    CapabilitiesContractEntryContract::CeyxError,
    CapabilitiesContractEntryContract::CeyxEvent,
    CapabilitiesContractEntryContract::CeyxFolder,
    CapabilitiesContractEntryContract::CeyxHealth,
    CapabilitiesContractEntryContract::CeyxInstallation,
    CapabilitiesContractEntryContract::CeyxLibraryRequest,
    CapabilitiesContractEntryContract::CeyxPage,
    CapabilitiesContractEntryContract::CeyxPerson,
    CapabilitiesContractEntryContract::CeyxPersonChange,
    CapabilitiesContractEntryContract::CeyxSessions,
    CapabilitiesContractEntryContract::CeyxSignOut,
];

/// The closed list of `formats` locales, in its order (DSG-4.12).
const LOCALES: [&str; 10] = [
    "es-ES", "es-MX", "es-AR", "es-BO", "es-CL", "es-CO", "es-PE", "es-US", "en-US", "en-GB",
];

/// The document of 0.5.0 for `role`, in the version of `major`, that may be kept until
/// `keep_until` (CON-12.12).
///
/// # Errors
///
/// `CYX_INTERNAL` when a locale or a contract major is outside the forms of the contract,
/// which the constants exclude.
pub(super) fn capabilities_document(
    values: &CapabilitiesValues,
    role: Role,
    major: ContractMajor,
    keep_until: Instant,
) -> Result<CapabilitiesDocument, Failure> {
    let locales = LOCALES
        .iter()
        .map(|locale| Language::parse(locale))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(Failure::internal)?;
    Ok(CapabilitiesDocument {
        administration: administration_of(role),
        contract: CapabilitiesContract::CeyxCapabilities,
        contract_version: document_version(major).to_owned(),
        ceyx_version: CURRENT_VERSION.to_string(),
        keep_until,
        contracts: served_contracts()?,
        accipiter: CapabilitiesAccipiter {
            version: values.versions.accipiter.clone(),
            contract_versions: BTreeMap::new(),
            functions: Vec::new(),
        },
        role: role_of(role),
        may: may_of(role),
        panel_types: CapabilitiesPanelTypesItem::ALL.to_vec(),
        size_classes: Vec::new(),
        operators: Vec::new(),
        design_defaults: CapabilitiesDesignDefaults { sets: Vec::new() },
        palettes: Vec::new(),
        themes: CapabilitiesThemesItem::ALL.to_vec(),
        typefaces: Vec::new(),
        unicode_version: values.versions.unicode.clone(),
        export_formats: Vec::new(),
        link_hosts: Vec::new(),
        limits: CapabilitiesLimits {
            contracts: BTreeMap::new(),
            r#use: BTreeMap::new(),
            accipiter: BTreeMap::new(),
        },
        languages: CapabilitiesLanguages {
            interface: CapabilitiesLanguagesInterfaceItem::ALL.to_vec(),
            locales,
            language: values.language,
            locale: values.locale.clone(),
        },
        commands: Vec::new(),
    })
}

/// Each served contract with each major this server supports (CON-1.17).
fn served_contracts() -> Result<Vec<CapabilitiesContractEntry>, Failure> {
    let mut entries = Vec::new();
    for contract in SERVED_CONTRACTS {
        for major in ContractMajor::SUPPORTED {
            let major =
                SafeInteger::new(i64::from(major.number())).ok_or_else(Failure::internal)?;
            entries.push(CapabilitiesContractEntry {
                contract,
                major,
                stops: None,
            });
        }
    }
    Ok(entries)
}

/// The names of `may` for `role`: each action of this version the role allows (ROL-2.5,
/// CON-12.12), in the order of the schema.
pub(super) fn may_of(role: Role) -> Vec<CapabilitiesMayItem> {
    CapabilitiesMayItem::ALL
        .into_iter()
        .filter(|item| {
            Action::from_name(item.as_str())
                .is_some_and(|action| action.exists() && action.allowed_to(role))
        })
        .collect()
}

/// The areas of Administration of 0.3.0 (ADM-3.4), only for an administrator (ADM-3.1).
pub(super) fn administration_of(role: Role) -> Option<Vec<CapabilitiesAdministrationItem>> {
    (role == Role::Administrator).then(|| CapabilitiesAdministrationItem::ALL.to_vec())
}

/// The role of the contract for `role`.
const fn role_of(role: Role) -> CapabilitiesRole {
    match role {
        Role::Reader => CapabilitiesRole::Reader,
        Role::Author => CapabilitiesRole::Author,
        Role::Administrator => CapabilitiesRole::Administrator,
    }
}

/// The canonical bytes of `document` (CON-1.5).
///
/// # Errors
///
/// `CYX_INTERNAL` when the document is over a limit of CON-12.9: more than 1 MiB, more than
/// 200 commands or more than 100 panel types.
pub(super) fn capabilities_bytes(document: &CapabilitiesDocument) -> Result<Vec<u8>, Failure> {
    let bytes = canonical_bytes(&write_capabilities(document));
    let within = bytes.len() <= MOST_BYTES
        && document.commands.len() <= MOST_COMMANDS
        && document.panel_types.len() <= MOST_PANEL_TYPES;
    if within {
        Ok(bytes)
    } else {
        Err(Failure::internal())
    }
}
