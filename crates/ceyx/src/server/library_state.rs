//! What the server shares for the library, Administration and Maintenance, built once from the
//! configuration and its secrets: the index and the names condemned, where the follower is, the
//! keys that sign and page, and the settings of 0.3.0 (STO-5, STO-9, CON-15.12, CON-31.2).

use std::time::Duration;

use ceyx_configuration::{Configuration, KeyPath, Secrets};
use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Identity;
use ceyx_crypto::{JsonWebKeySet, SigningKey, public_key_set};
use ceyx_edits::DefinitionCheck;
use ceyx_index::condemned::CondemnedNames;
use ceyx_index::library::{LibraryIndex, TextNameForm};
use ceyx_index::snapshot::IndexStart;
use ceyx_library::import::ImportSlots;
use ceyx_maintenance::MaintenanceSettings;
use ceyx_roles::DeclaredGroups;
use ceyx_storage::sequence::StepWriter;
use ceyx_text::collation::InterfaceLanguage;
use ceyx_web_door::Application;
use ceyx_web_door::admin::NamedGroups;
use ceyx_web_door::cursor::CursorKeys;
use tokio::sync::Mutex as AsyncMutex;

use super::application::application;
use super::client_key::private_key_document;
use super::configuration_hash::configuration_hash;
use super::fail_closed::AccessOfStorage;
use super::following::Following;
use super::library_events::OwnActs;

/// The settings of the library and of Maintenance, read once at start.
pub(crate) struct LibrarySettings {
    /// The depth of folders, `limits.folder_depth` (CON-17.8).
    pub(crate) levels: usize,
    /// How long the trash bin keeps an item, `keep.trash` (CFG-6.2).
    pub(crate) keep_trash: Duration,
    /// When a personal folder is unused, `keep.unused_personal_folders` (CFG-6.10).
    pub(crate) keep_unused: Duration,
    /// The settings of the turns (STO-7.4).
    pub(crate) turns: MaintenanceSettings,
    /// The requests per minute of a person, `limits.requests_per_minute` (ADM-5.1).
    pub(crate) requests_per_minute: u64,
    /// The name of the server, `server.name` (CFG-2.15).
    pub(crate) server_name: String,
    /// The language of the installation, for a person who chose none (CFG-9.1).
    pub(crate) language: InterfaceLanguage,
    /// The hash of the configuration, which the signs of life carry (STO-7.5).
    pub(crate) hash: Identity,
}

/// What the server shares for the library, Administration and Maintenance.
pub(crate) struct LibraryState {
    /// The writer of the plain steps of the server.
    pub(crate) writer: StepWriter<'static>,
    /// The form of CNV-4.2 of names (STO-3.13).
    pub(crate) forms: TextNameForm,
    /// The groups a grant may name (CON-17.1).
    pub(crate) declared: DeclaredGroups,
    /// The groups the configuration names (CON-67.3).
    pub(crate) groups: NamedGroups,
    /// The library in the index (STO-5.2).
    pub(crate) index: LibraryIndex,
    /// The condemned names of content (STO-9.5).
    pub(crate) condemned: CondemnedNames,
    /// Where the index is at the start of the server (STO-5.16).
    pub(crate) start: IndexStart,
    /// Where the follower is, for whoever asks the index (STO-5.10).
    pub(crate) following: Following,
    /// The folder tree and the grants of storage, for when the index is not trusted (STO-5.17).
    pub(crate) access: AccessOfStorage,
    /// The acts this server made and has not told yet (CON-14.13).
    pub(crate) own_acts: OwnActs,
    /// Held while what an act changed is told and kept in the index, so that each change is
    /// told once, from the state before it (CON-14.13).
    pub(crate) applying: AsyncMutex<()>,
    /// The imports running (EXP-7.5).
    pub(crate) slots: ImportSlots,
    /// The keys of the cursors (CON-31.2).
    pub(crate) cursors: CursorKeys,
    /// The first key of `keys.signing`, which signs the digests (SGN-11.1).
    pub(crate) signing: SigningKey,
    /// The published keys, which the digests are verified with (CON-15.12).
    pub(crate) published: JsonWebKeySet,
    /// The browser application, with the files of the other versions stored (ADM-11.1).
    pub(crate) application: Application,
    /// The check of a version (CON-6).
    pub(crate) check: DefinitionCheck,
    /// The settings.
    pub(crate) settings: LibrarySettings,
}

/// The keys of `keys.signing` of `secrets`, in their order (CFG-3.23, REL-3.6).
///
/// # Errors
///
/// `CYX_INTERNAL` when an item is not a signing key, which the configuration refuses before a
/// server starts.
pub(crate) fn signing_keys(secrets: &Secrets) -> Result<Vec<SigningKey>, Failure> {
    let path = KeyPath::from_parts("keys", "signing").ok_or_else(Failure::internal)?;
    secrets
        .list(&path)
        .unwrap_or_default()
        .iter()
        .map(|value| signing_key(value.expose()).ok_or_else(Failure::internal))
        .collect()
}

/// The key of an item of `keys.signing`: 64 hexadecimal digits (REL-3.6) or a PEM block
/// (CFG-3.23); `None` when it is neither.
fn signing_key(item: &[u8]) -> Option<SigningKey> {
    SigningKey::from_hexadecimal(item).ok().or_else(|| {
        let document = private_key_document(item)?;
        SigningKey::from_pkcs8(&document).ok()
    })
}

impl LibraryState {
    /// The state of `configuration` and `secrets`, both checked, for the server whose plain
    /// steps `writer` writes; the index holds nothing yet.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when a key the registry of 0.3.0 requires or gives a default is missing.
    pub(crate) fn read(
        configuration: &Configuration,
        secrets: &Secrets,
        writer: StepWriter<'static>,
    ) -> Result<Self, Failure> {
        let settings = LibrarySettings::read(configuration, secrets)?;
        let keys = signing_keys(secrets)?;
        let set = canonical_bytes(&public_key_set(&keys));
        let imports = integer(configuration, "limits", "imports_at_once")?;
        Ok(Self {
            writer,
            forms: TextNameForm::new()?,
            declared: DeclaredGroups::from_configuration(configuration),
            groups: NamedGroups::from_configuration(configuration),
            index: LibraryIndex::new(),
            condemned: CondemnedNames::new(),
            start: IndexStart::new(),
            following: Following::default(),
            access: AccessOfStorage::default(),
            own_acts: OwnActs::default(),
            applying: AsyncMutex::new(()),
            slots: ImportSlots::new(usize::try_from(imports).map_err(|_| Failure::internal())?),
            cursors: CursorKeys::from_secrets(secrets)?,
            published: JsonWebKeySet::read(&set).map_err(|_| Failure::internal())?,
            signing: keys.into_iter().next().ok_or_else(Failure::internal)?,
            application: application(),
            check: DefinitionCheck::default(),
            settings,
        })
    }
}

impl LibrarySettings {
    /// The settings of `configuration`; `secrets` give the identifiers of its keys.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when a key is missing.
    fn read(configuration: &Configuration, secrets: &Secrets) -> Result<Self, Failure> {
        let duration = |name| {
            configuration
                .duration(&key("keep", name)?)
                .map(|duration| Duration::from_millis(duration.as_milliseconds()))
                .ok_or_else(Failure::internal)
        };
        let levels = integer(configuration, "limits", "folder_depth")?;
        let language = configuration.choice(&key("language", "default")?);
        Ok(Self {
            levels: usize::try_from(levels).map_err(|_| Failure::internal())?,
            keep_trash: duration("trash")?,
            keep_unused: duration("unused_personal_folders")?,
            turns: MaintenanceSettings::read(configuration)?,
            requests_per_minute: integer(configuration, "limits", "requests_per_minute")?,
            server_name: configuration
                .text(&key("server", "name")?)
                .unwrap_or_default()
                .to_owned(),
            language: if language == Some("es") {
                InterfaceLanguage::Spanish
            } else {
                InterfaceLanguage::English
            },
            hash: configuration_hash(configuration, secrets)?,
        })
    }
}

/// The key `table.name`.
///
/// # Errors
///
/// `CYX_INTERNAL` when it is not a key.
fn key(table: &str, name: &str) -> Result<KeyPath, Failure> {
    KeyPath::from_parts(table, name).ok_or_else(Failure::internal)
}

/// The integer of `table.name`, 0 or more.
///
/// # Errors
///
/// `CYX_INTERNAL` when it is missing or negative.
fn integer(configuration: &Configuration, table: &str, name: &str) -> Result<u64, Failure> {
    configuration
        .integer(&key(table, name)?)
        .and_then(|value| u64::try_from(value).ok())
        .ok_or_else(Failure::internal)
}
