//! A server of the library over a store: what its acts, its lists and its turns use
//! (STO-12.21), kept for the whole run.

use std::time::Duration;

use ceyx_activity_log::record::Recorder;
use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;
use ceyx_index::library::TextNameForm;
use ceyx_library::entry::PanelUses;
use ceyx_library::folder::{FolderActs, FolderReading, Witnesses};
use ceyx_roles::{DeclaredGroups, RoleGrants};
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{ContentName, StepWriter};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::KeptTree;
use ceyx_telemetry::Metrics;
use tokio::sync::Mutex;

use crate::people::configuration;

/// The depth of folders, the default of `limits.folder_depth` (CON-17.8).
pub(crate) const LEVELS: usize = 8;

/// How long the trash bin keeps an item (CON-16.8).
const KEEP_TRASH: Duration = Duration::from_hours(30 * 24);

/// The version the feed registers.
const CEYX_VERSION: &str = "0.3.0";

/// `value`, kept for the whole run.
pub(crate) fn kept<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

/// No content is condemned.
pub(crate) struct NoneCondemned;

impl CondemnedContent for NoneCondemned {
    fn is_condemned(&self, _: &ContentName) -> Result<bool, Failure> {
        Ok(false)
    }
}

/// No entry uses a library panel: the data holds dashboards only (STO-12.20).
pub(crate) struct NoUses;

impl PanelUses for NoUses {
    fn used_in(
        &self,
        _: &ceyx_contracts::document::Identifier,
    ) -> Result<Vec<ceyx_contracts::document::Identifier>, Failure> {
        Ok(Vec::new())
    }
}

/// A server of the library.
pub(crate) struct LibraryServer {
    /// Its store.
    pub(crate) store: &'static dyn ObjectStore,
    /// The writer of its steps.
    pub(crate) writer: &'static StepWriter<'static>,
    /// Its activity log.
    pub(crate) recorder: &'static Recorder<'static>,
    /// Its feed.
    pub(crate) feed: &'static Mutex<FeedWriter<'static>>,
    /// The condemned content it holds.
    pub(crate) condemned: &'static dyn CondemnedContent,
    /// The roles of groups.
    pub(crate) roles: &'static RoleGrants,
    /// The declared groups.
    pub(crate) declared: DeclaredGroups,
    /// The form of names.
    pub(crate) forms: &'static TextNameForm,
    /// What it keeps of the folder tree.
    pub(crate) kept: &'static KeptTree,
}

impl LibraryServer {
    /// A server over `store`, its feed registered (STO-5.9).
    ///
    /// # Errors
    ///
    /// The failure of the registration or of the configuration.
    pub(crate) async fn start(
        store: &'static dyn ObjectStore,
        clock: &'static dyn Clock,
        randomness: &'static dyn Randomness,
        condemned: &'static dyn CondemnedContent,
    ) -> Result<Self, Failure> {
        let version = Version::parse(CEYX_VERSION).ok_or_else(Failure::internal)?;
        let feed = FeedWriter::start(store, clock, randomness, version).await?;
        let server = feed.identity().clone();
        let steps = |server| StepWriter {
            store,
            clock,
            randomness,
            server,
        };
        let configuration = configuration()?;
        Ok(Self {
            store,
            writer: kept(steps(server.clone())),
            recorder: kept(Recorder::new(steps(server), Metrics::disabled())),
            feed: kept(Mutex::new(feed)),
            condemned,
            roles: kept(RoleGrants::from_configuration(&configuration)),
            declared: DeclaredGroups::from_configuration(&configuration),
            forms: kept(TextNameForm::new()?),
            kept: kept(KeptTree::default()),
        })
    }

    /// What its acts need.
    pub(crate) fn acts(&self) -> FolderActs<'static> {
        FolderActs {
            reading: FolderReading {
                store: self.store,
                forms: self.forms,
                roles: self.roles,
                kept: self.kept,
            },
            writer: self.writer,
            witnesses: Witnesses {
                recorder: self.recorder,
                feed: self.feed,
            },
            condemned: self.condemned,
            levels: LEVELS,
            keep_trash: KEEP_TRASH,
        }
    }
}
