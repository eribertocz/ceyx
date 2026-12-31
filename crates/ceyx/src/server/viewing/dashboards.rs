//! The published versions of dashboards for Viewing: who may view one now is asked of the index, as the
//! lists of the library do (STO-5.4), and what it holds is kept in memory, for a version never changes.
//!
//! An opening keeps its version when another is published (CON-9.11): that one is looked for among the
//! last acts on the dashboard. A version that was never published is not found, for it is of an author.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, Identifier, MaxDepth, MaxDocumentBytes,
    read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    DashboardDocument, EntryStateContentName, EntryStateDocument, Identity, read_dashboard,
};
use ceyx_index::library::PublishedAnswer;
use ceyx_library::entry::{
    ListViewer, entry_sequence, read_entry, read_entry_place, state_of_body,
};
use ceyx_roles::{Acting, Asker};
use ceyx_storage::sequence::{ContentName, StepNumber, StepRead, read_content, read_step};
use ceyx_storage::store::ReadOutcome;
use ceyx_storage::tree::read_tree;
use ceyx_text::normalization::is_nfc;
use ceyx_viewing::{Dashboards, Reader, ServerFuture, StoredDashboard};

use crate::server::handlers::ServerPorts;
use crate::server::watched_store::hexadecimal;

/// The kind of an entry that is a dashboard.
const DASHBOARD: &str = "dashboard";

/// The version of `ceyx.dashboard` this server reads.
const DOCUMENT_VERSION: &str = "1.0.0";

/// The largest dashboard (CON-2.24).
const MOST_DASHBOARD_BYTES: u64 = 2_000_000;

/// The deepest (CON-2.24).
const DEEPEST_DASHBOARD: u32 = 24;

/// The most bytes of documents kept: some hundreds of dashboards of a common size.
const MOST_KEPT_BYTES: usize = 32 << 20;

/// The most acts on a dashboard looked back at for a version that is no longer the published one.
const MOST_LOOKED_BACK: usize = 100;

/// `CYX_LIB_NOT_FOUND`: the same for a dashboard that does not exist, one never published and one the
/// person may not view (CON-13.4).
const fn not_found() -> Failure {
    Failure::new(ErrorCode::LIB_NOT_FOUND)
}

/// `CYX_STO_CORRUPT`: a stored object is damaged.
const fn corrupt() -> Failure {
    Failure::new(ErrorCode::STO_CORRUPT)
}

/// The identity of the digest `digits`.
fn identity(digits: &str) -> Result<Identity, Failure> {
    Identity::parse(&format!("sha256:{digits}")).ok_or_else(Failure::internal)
}

/// A version kept.
struct Kept {
    /// What it holds.
    definition: Arc<DashboardDocument>,
    /// The bytes of its document.
    bytes: usize,
    /// When it was used last, counted in uses.
    used: u64,
}

/// What is kept.
#[derive(Default)]
struct Memory {
    /// Each version that was published, by its dashboard.
    versions: BTreeMap<(Identifier, Identity), Kept>,
    /// How many times one was used.
    uses: u64,
    /// The bytes of them all.
    bytes: usize,
}

/// The published versions read last: the one used longest ago leaves when they take too much.
#[derive(Default)]
pub(super) struct PublishedVersions(Mutex<Memory>);

impl PublishedVersions {
    /// What is kept, whole between two statements.
    fn memory(&self) -> MutexGuard<'_, Memory> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The version `version` of `dashboard`, when it is kept.
    fn of(&self, dashboard: &Identifier, version: &Identity) -> Option<StoredDashboard> {
        let mut memory = self.memory();
        memory.uses += 1;
        let used = memory.uses;
        let kept = memory
            .versions
            .get_mut(&(dashboard.clone(), version.clone()))?;
        kept.used = used;
        Some(StoredDashboard {
            version: version.clone(),
            definition: Arc::clone(&kept.definition),
        })
    }

    /// Keeps `stored`, a published version of `dashboard` whose document takes `bytes`.
    fn keep(&self, dashboard: &Identifier, stored: &StoredDashboard, bytes: usize) {
        let mut memory = self.memory();
        memory.uses += 1;
        let kept = Kept {
            definition: Arc::clone(&stored.definition),
            bytes,
            used: memory.uses,
        };
        memory.bytes += bytes;
        let key = (dashboard.clone(), stored.version.clone());
        if let Some(before) = memory.versions.insert(key, kept) {
            memory.bytes = memory.bytes.saturating_sub(before.bytes);
        }
        while memory.bytes > MOST_KEPT_BYTES {
            let oldest = memory.versions.iter().min_by_key(|(_, kept)| kept.used);
            let Some(oldest) = oldest.map(|(key, _)| key.clone()) else {
                return;
            };
            if let Some(released) = memory.versions.remove(&oldest) {
                memory.bytes = memory.bytes.saturating_sub(released.bytes);
            }
        }
    }
}

/// The dashboard `bytes` hold, read strictly within the limits of CON-2.24.
fn dashboard_in(bytes: &[u8]) -> Option<DashboardDocument> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_DASHBOARD_BYTES)?,
        depth: MaxDepth::new(DEEPEST_DASHBOARD)?,
    };
    let versions = [ContractVersion::parse(DOCUMENT_VERSION)?];
    let read = read_document(bytes, ContractName::Dashboard, &versions, limits, &is_nfc);
    read_dashboard(&read.ok()?).ok()
}

/// The content of the version `version` that `state` has published, when it is that one.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the name of the content is not one.
fn published_in(
    state: &EntryStateDocument,
    version: &Identity,
) -> Result<Option<ContentName>, Failure> {
    let content = state.published.as_ref().map(|published| &published.content);
    let is_it = |content: &&EntryStateContentName| {
        version.as_str().strip_prefix("sha256:") == Some(content.sha256.as_str())
    };
    content.filter(is_it).map(name_of).transpose()
}

/// The name of the content `content`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is not one.
fn name_of(content: &EntryStateContentName) -> Result<ContentName, Failure> {
    let digit = |place| content.sha256.get(place * 2..place * 2 + 2);
    let mut digest = [0_u8; 32];
    for (place, byte) in digest.iter_mut().enumerate() {
        let read = digit(place).and_then(|pair| u8::from_str_radix(pair, 16).ok());
        *byte = read.ok_or_else(corrupt)?;
    }
    let generation = u32::try_from(content.generation.get()).map_err(|_| corrupt())?;
    ContentName::new(digest, generation).map_err(|_| corrupt())
}

impl ServerPorts {
    /// The published version of the dashboard `id` when `reader` may view it now (STO-5.4).
    ///
    /// # Errors
    ///
    /// `CYX_LIB_NOT_FOUND`; the failure of the index or of storage.
    async fn current_version(
        &self,
        reader: &Reader,
        id: &Identifier,
    ) -> Result<ContentName, Failure> {
        let shared = self.0;
        shared.read_access().await?;
        let acting = if reader.is_screen {
            Acting::Screen
        } else {
            Acting::Person
        };
        let asker = Asker {
            person: &reader.person,
            role: reader.role,
            groups: &reader.groups,
            acting,
        };
        let index = &shared.library.index;
        let answer = {
            let viewer = ListViewer::new(asker, &shared.grants, index, self)?;
            index.published(self, &viewer, id)?
        };
        match answer {
            PublishedAnswer::Published(content) => {
                let state = index.entry_state(id)?.ok_or_else(not_found)?;
                let is_dashboard = state_of_body(&state.body, id)?.kind.as_str() == DASHBOARD;
                is_dashboard.then_some(content).ok_or_else(not_found)
            }
            PublishedAnswer::NotPublished => Err(not_found()),
            PublishedAnswer::ReadStorage => self.version_of_storage(asker, id).await,
        }
    }

    /// As [`ServerPorts::current_version`], from storage: the index does not know yet how an act on the
    /// dashboard ended (STO-5.8).
    ///
    /// # Errors
    ///
    /// Those of [`ServerPorts::current_version`].
    async fn version_of_storage(
        &self,
        asker: Asker<'_>,
        id: &Identifier,
    ) -> Result<ContentName, Failure> {
        let shared = self.0;
        let entry = read_entry(shared.store, id).await?.ok_or_else(not_found)?;
        let state = &entry.state;
        if state.trash.is_some() || state.kind.as_str() != DASHBOARD {
            return Err(not_found());
        }
        let tree = read_tree(shared.store, &shared.library.forms).await?;
        let place = read_entry_place(shared.store, &tree, &state.folder, None, &shared.grants);
        if place.await?.may(&asker, &shared.grants).is_empty() {
            return Err(not_found());
        }
        let published = state.published.as_ref().ok_or_else(not_found)?;
        name_of(&published.content)
    }

    /// The content of the version `version` of the dashboard `id`, once published, among its last acts.
    ///
    /// # Errors
    ///
    /// `CYX_LIB_NOT_FOUND` when none of them published it; the failure of storage.
    async fn earlier_version(
        &self,
        id: &Identifier,
        version: &Identity,
    ) -> Result<ContentName, Failure> {
        let shared = self.0;
        let sequence = entry_sequence(id)?;
        let last = shared
            .library
            .index
            .entry_state(id)?
            .ok_or_else(not_found)?;
        let steps =
            std::iter::successors(Some(last.number), |number: &StepNumber| number.previous());
        for number in steps.take(MOST_LOOKED_BACK) {
            let StepRead::Found(step) = read_step(shared.store, &sequence, number).await? else {
                break;
            };
            let Some(body) = step.document().body.as_ref() else {
                continue;
            };
            let Ok(state) = state_of_body(body, id) else {
                continue;
            };
            if let Some(content) = published_in(&state, version)? {
                return Ok(content);
            }
        }
        Err(not_found())
    }

    /// The version `version` of `dashboard` as it is stored in `content`, which is then kept.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the content is missing or is not a dashboard; the failure of storage.
    async fn stored_version(
        &self,
        dashboard: &Identifier,
        version: Identity,
        content: &ContentName,
    ) -> Result<StoredDashboard, Failure> {
        let shared = self.0;
        let read = read_content(shared.store, content, MOST_DASHBOARD_BYTES).await?;
        let ReadOutcome::Found(bytes) = read else {
            return Err(corrupt());
        };
        let definition = dashboard_in(&bytes).ok_or_else(corrupt)?;
        let stored = StoredDashboard {
            version,
            definition: Arc::new(definition),
        };
        let versions = &shared.viewing.versions;
        versions.keep(dashboard, &stored, bytes.len());
        Ok(stored)
    }
}

impl Dashboards for ServerPorts {
    fn published<'a>(
        &'a self,
        reader: &'a Reader,
        dashboard: &'a Identifier,
        version: Option<&'a Identity>,
    ) -> ServerFuture<'a, StoredDashboard> {
        Box::pin(async move {
            let content = self.current_version(reader, dashboard).await?;
            let current = identity(&hexadecimal(&content.digest()))?;
            let asked = version.unwrap_or(&current);
            if let Some(kept) = self.0.viewing.versions.of(dashboard, asked) {
                return Ok(kept);
            }
            let content = if *asked == current {
                content
            } else {
                self.earlier_version(dashboard, asked).await?
            };
            self.stored_version(dashboard, asked.clone(), &content)
                .await
        })
    }
}
