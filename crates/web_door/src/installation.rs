//! `ceyx.installation` (CON-43.1, CON-43.2): what the browser receives before a session, from
//! the configuration and the brand, served by `GET /installation`.

use ceyx_configuration::{Configuration, KeyPath};
use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    InstallationContract, InstallationDocument, InstallationIssuersItem, InstallationLanguage,
    Language, write_installation,
};
use ceyx_http_server::{Caching, ContractMajor, Reply, ReplyBody, Status};

use crate::brand::Brand;
use crate::contract_version::document_version;

/// The values of the configuration that `ceyx.installation` carries (CON-43.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallationValues {
    /// `brand.name`, when it is set.
    name: Option<String>,
    /// `help.address`, when it is set (CFG-9.5).
    help: Option<String>,
    /// `server.development` (ADM-8.8).
    development: bool,
    /// `language.default` (CFG-9.1).
    language: InstallationLanguage,
    /// `language.locale` (CFG-9.2).
    locale: Language,
    /// The `id` and the name of each entry of `identity.issuers`, in its order: never an address
    /// (REL-5.8).
    issuers: Vec<InstallationIssuersItem>,
}

/// The key `table.key` of the configuration.
fn key(table: &str, name: &str) -> Result<KeyPath, Failure> {
    KeyPath::from_parts(table, name).ok_or_else(Failure::internal)
}

impl InstallationValues {
    /// The values of `configuration`, read against the registry of this version: a key with
    /// a default always has a value.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when `configuration` lacks the language or the locale, which the
    /// registry of 0.2.0 always gives.
    pub fn read(configuration: &Configuration) -> Result<Self, Failure> {
        let text = |table, name| -> Result<Option<String>, Failure> {
            Ok(configuration.text(&key(table, name)?).map(str::to_owned))
        };
        let language = configuration
            .choice(&key("language", "default")?)
            .and_then(InstallationLanguage::from_text)
            .ok_or_else(Failure::internal)?;
        let locale = configuration
            .choice(&key("language", "locale")?)
            .and_then(Language::parse)
            .ok_or_else(Failure::internal)?;
        let help = configuration
            .address(&key("help", "address")?)
            .map(str::to_owned);
        Ok(Self {
            name: text("brand", "name")?,
            help,
            development: configuration.boolean(&key("server", "development")?) == Some(true),
            language,
            locale,
            issuers: configuration
                .issuers()
                .map(|entry| InstallationIssuersItem {
                    id: entry.id().clone(),
                    name: entry.name().to_owned(),
                })
                .collect(),
        })
    }
}

/// The canonical bytes of the document `ceyx.installation` of `values` and `brand`, in the
/// newest contract major: `GET /installation` is outside `/api`, so a request names none
/// (CON-29.4). A field whose key is not configured is absent (CON-43.2), as `issuers` is with one
/// (REL-5.8).
pub(crate) fn installation_bytes(values: &InstallationValues, brand: &Brand) -> Vec<u8> {
    let document = InstallationDocument {
        contract: InstallationContract::CeyxInstallation,
        contract_version: document_version(ContractMajor::NEWEST).to_owned(),
        development: values.development,
        help: values.help.clone(),
        issuers: (values.issuers.len() > 1).then(|| values.issuers.clone()),
        language: values.language,
        locale: values.locale.clone(),
        logo_dark: brand.logo_dark_path(),
        logo_light: brand.logo_light_path(),
        name: values.name.clone(),
        scale: brand.scale(),
        typeface: None,
    };
    canonical_bytes(&write_installation(&document))
}

/// The answer of `GET /installation` (CON-43.1): the document, revalidated at every load.
pub(crate) fn installation_reply(document: Vec<u8>) -> Reply {
    Reply::new(Status::Ok, ReplyBody::Json(document)).with_caching(Caching::Revalidate)
}
