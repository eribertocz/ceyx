//! The tests of the folders (CON-17, CON-51, ROL-10), over a store in memory with the real
//! recorder and feed of a server, one file per part.

mod acts;
pub(crate) mod at_once;
mod at_size;
pub(crate) mod grants;
mod outcomes;
pub(crate) mod personal;
mod reading;
pub(crate) mod store;

use ceyx_activity_log::read::{Filters, read_page};
use ceyx_activity_log::record::{Door, Recorder};
use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_configuration::{Configuration, Registry, read};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordOutcome, FolderDocument, Identity, Uuid,
};
use ceyx_roles::{Acting, Asker, DeclaredGroups, Groups, Person, Role, RoleGrants};
use ceyx_storage::claim::FoldedName;
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{ContentName, StepWriter};
use ceyx_storage::tree::{HeldTree, KeptTree, NameForm, read_tree};
use ceyx_telemetry::Metrics;
use tokio::sync::Mutex;

use super::{
    FolderActs, FolderReading, Requester, TreeRequest, Viewer, Witnesses, read_folder, run_tree_act,
};
pub(crate) use store::MemoryStore;

/// The first instant of the tests: 2026-12-18T09:00:00Z.
pub(crate) const START_NANOSECONDS: i128 = 1_797_584_400_000_000_000;

/// The issuer of the people of the tests, invented.
pub(crate) const ISSUER: &str = "https://id.example.test";

/// The depth of folders of the tests, the default of `limits.folder_depth` (CON-17.8).
pub(crate) const LEVELS: usize = 8;

/// The configuration of the tests, its absolute folder of storage at `{FOLDER}`: `bi-admins`
/// administrators, `bi-authors` and `sales` authors, `bi-readers` readers; `sales`, `finance` and `bi-readers` declared.
const CONFIGURATION: &str = "[storage]\nfolder = {FOLDER}\n\n\
     [server]\naddress = \"https://ceyx.example.com\"\n\
     tls_certificate = { file = \"/run/ceyx/certificate.pem\" }\n\
     tls_key = { file = \"/run/ceyx/key.pem\" }\n\n\
     [identity]\nissuer = \"https://id.example.com\"\nclient_id = \"ceyx\"\n\
     client_secret = { env = \"CEYX_CLIENT_SECRET\" }\n\n\
     [keys]\nsessions = [{ env = \"CEYX_SESSION_KEY\" }]\n\
     signing = [{ file = \"/run/ceyx/signing.pem\" }]\n\n\
     [accipiter]\nresource = \"https://accipiter.example.com\"\n\n\
     [roles]\nadministrators = [\"bi-admins\"]\nauthors = [\"bi-authors\", \"sales\"]\n\
     readers = [\"bi-readers\"]\n\
     shareable_groups = [{ group = \"sales\", name = \"Sales\" }, \
     { group = \"finance\", name = \"Finance\" }, { group = \"bi-readers\", name = \"Readers\" }]\n";

/// The form of names of the tests: lowercase.
pub(crate) struct Lowercase;

impl NameForm for Lowercase {
    fn form(&self, name: &str) -> FoldedName {
        FoldedName::new(&name.to_lowercase()).unwrap()
    }
}

/// No content is condemned.
pub(crate) struct NoneCondemned;

impl CondemnedContent for NoneCondemned {
    fn is_condemned(&self, _: &ContentName) -> Result<bool, Failure> {
        Ok(false)
    }
}

/// A server of the tests over its store in memory.
pub(crate) struct World {
    /// The store.
    pub(crate) store: &'static MemoryStore,
    /// The clock.
    pub(crate) clock: &'static ManualClock,
    /// The writer of steps.
    pub(crate) writer: &'static StepWriter<'static>,
    /// The recorder.
    pub(crate) recorder: &'static Recorder<'static>,
    /// The feed.
    pub(crate) feed: &'static Mutex<FeedWriter<'static>>,
    /// The roles of groups.
    pub(crate) roles: &'static RoleGrants,
    /// The declared groups.
    pub(crate) declared: DeclaredGroups,
    /// What the server keeps of the folder tree.
    pub(crate) kept: &'static KeptTree,
}

/// `value`, kept for the whole test.
pub(crate) fn kept<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

impl World {
    /// A server with an empty store.
    pub(crate) async fn new() -> Self {
        let store: &'static MemoryStore = kept(MemoryStore::default());
        let clock = kept(ManualClock::new(WallTime::from_unix_nanoseconds(
            START_NANOSECONDS,
        )));
        let bytes = (0..1_048_576_u32)
            .map(|index| u8::try_from(index.wrapping_mul(7) % 251).unwrap())
            .collect();
        let randomness = kept(ScriptedRandomness::new(bytes));
        let server = Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap();
        let writer = kept(StepWriter {
            store,
            clock,
            randomness,
            server: server.clone(),
        });
        let recorder_steps = StepWriter {
            store,
            clock,
            randomness,
            server,
        };
        let recorder = kept(Recorder::new(recorder_steps, Metrics::disabled()));
        let version = Version::parse("0.3.0").unwrap();
        let feed = FeedWriter::start(store, clock, randomness, version)
            .await
            .unwrap();
        let configuration = configuration();
        Self {
            store,
            clock,
            writer,
            recorder,
            feed: kept(Mutex::new(feed)),
            roles: kept(RoleGrants::from_configuration(&configuration)),
            declared: DeclaredGroups::from_configuration(&configuration),
            kept: kept(KeptTree::default()),
        }
    }

    /// How folders are read.
    pub(crate) fn reading(&self) -> FolderReading<'static> {
        FolderReading {
            store: self.store,
            forms: &Lowercase,
            roles: self.roles,
            kept: self.kept,
        }
    }

    /// What the acts need.
    pub(crate) fn acts(&self) -> FolderActs<'static> {
        FolderActs {
            reading: self.reading(),
            writer: self.writer,
            witnesses: Witnesses {
                recorder: self.recorder,
                feed: self.feed,
            },
            condemned: &NoneCondemned,
            levels: LEVELS,
            keep_trash: std::time::Duration::from_hours(30 * 24),
        }
    }

    /// What the acts of another server over the same store need: it keeps a tree of its own.
    pub(crate) fn acts_of_another(&self) -> FolderActs<'static> {
        let acts = self.acts();
        let reading = FolderReading {
            kept: kept(KeptTree::default()),
            ..acts.reading
        };
        FolderActs { reading, ..acts }
    }

    /// The tree in storage.
    pub(crate) async fn tree(&self) -> HeldTree {
        read_tree(self.store, &Lowercase).await.unwrap()
    }

    /// The acts on items of the activity log and the outcome a reader receives of each (CON-15.4),
    /// by the name of the act.
    pub(crate) async fn outcomes(&self) -> Vec<(ActivityRecordAct, ActivityRecordOutcome)> {
        let page = read_page(self.store, &Filters::default(), 200)
            .await
            .unwrap();
        let mut outcomes: Vec<_> = page
            .records
            .iter()
            .filter(|record| record.act != ActivityRecordAct::ChainOpened)
            .map(|record| (record.act, record.outcome))
            .collect();
        outcomes.sort_by_key(|(act, _)| act.as_str());
        outcomes
    }

    /// How many steps the sequence `prefix` has.
    pub(crate) fn steps(&self, sequence: &str) -> usize {
        self.store.count(&format!("{sequence}/"))
    }

    /// Runs `request` for `who`.
    pub(crate) async fn act(
        &self,
        who: &Someone,
        request: TreeRequest,
    ) -> Result<Identifier, Failure> {
        run_tree_act(self.acts(), &who.requester(), &request).await
    }

    /// Creates the folder `name` in `parent` as `who`, and answers its `id`.
    pub(crate) async fn create(
        &self,
        who: &Someone,
        parent: Option<&Identifier>,
        name: &str,
    ) -> Identifier {
        let request = TreeRequest::Create {
            parent: parent.cloned(),
            name: name.to_owned(),
        };
        self.act(who, request).await.unwrap()
    }

    /// The folder `id` as `who` reads it.
    pub(crate) async fn read(
        &self,
        who: &Someone,
        id: &Identifier,
    ) -> Result<FolderDocument, Failure> {
        read_folder(self.reading(), &who.viewer(), id).await
    }

    /// The state of the folder `id` as an administrator reads it.
    pub(crate) async fn on(&self, id: &Identifier) -> Identity {
        self.read(&Someone::administrator(), id)
            .await
            .unwrap()
            .identity
    }
}

/// The configuration of the tests.
pub(crate) fn configuration() -> Configuration {
    let folder = if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    };
    let text = CONFIGURATION.replace("{FOLDER}", folder);
    read(&text, &Registry::installation_0_3_0()).unwrap()
}

/// A person of the tests: who they are, their role, groups and name.
pub(crate) struct Someone {
    /// The person.
    pub(crate) person: Person,
    /// Their role.
    pub(crate) role: Role,
    /// Their groups.
    pub(crate) groups: Groups,
    /// Their name in `ceyx.person`.
    pub(crate) name: Option<String>,
    /// How they act.
    pub(crate) acting: Acting<'static>,
}

impl Someone {
    /// The person `subject` of `role` in `groups`, named `name`.
    pub(crate) fn new(subject: &str, role: Role, groups: &[&str], name: Option<&str>) -> Self {
        let claim = ceyx_contracts::document::Node::List(
            groups
                .iter()
                .map(|group| ceyx_contracts::document::Node::Text((*group).to_owned()))
                .collect(),
        );
        Self {
            person: Person {
                issuer: ISSUER.to_owned(),
                subject: subject.to_owned(),
            },
            role,
            groups: Groups::from_claim(Some(&claim)),
            name: name.map(str::to_owned),
            acting: Acting::Person,
        }
    }

    /// The administrator of the tests.
    pub(crate) fn administrator() -> Self {
        Self::new("ada", Role::Administrator, &["bi-admins"], Some("Ada"))
    }

    /// An author in `groups`.
    pub(crate) fn author(subject: &str, groups: &[&str]) -> Self {
        Self::new(subject, Role::Author, groups, Some("Ana"))
    }

    /// A reader in `groups`.
    pub(crate) fn reader(subject: &str, groups: &[&str]) -> Self {
        Self::new(subject, Role::Reader, groups, Some("Rui"))
    }

    /// Their session.
    pub(crate) fn asker(&self) -> Asker<'_> {
        Asker {
            person: &self.person,
            role: self.role,
            groups: &self.groups,
            acting: self.acting,
        }
    }

    /// Them as a viewer.
    pub(crate) fn viewer(&self) -> Viewer<'_> {
        Viewer {
            asker: self.asker(),
            name: self.name.as_deref(),
        }
    }

    /// Them asking through the browser.
    pub(crate) fn requester(&self) -> Requester<'_> {
        Requester {
            viewer: self.viewer(),
            door: Door::Browser,
            request_id: Uuid::parse("01938f2a-0000-7000-8000-0000000000aa").unwrap(),
        }
    }

    /// Their personal folder's owner.
    pub(crate) fn owner(&self) -> ceyx_storage::tree::FolderOwner {
        ceyx_storage::tree::FolderOwner {
            issuer: self.person.issuer.clone(),
            subject: self.person.subject.clone(),
        }
    }
}

/// The code of `result`'s failure.
pub(crate) fn code<T: std::fmt::Debug>(result: Result<T, Failure>) -> &'static str {
    result.unwrap_err().code_text()
}
