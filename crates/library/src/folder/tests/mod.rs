//! The tests of the folders (CON-17, CON-51, ROL-10), over a store in memory with the real
//! recorder and feed of a server, one file per part.

mod acts;
mod grants;
mod personal;
mod reading;
mod store;

use ceyx_activity_log::record::{Door, Recorder};
use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_configuration::{Configuration, Registry, read};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{FolderDocument, Identity, Uuid};
use ceyx_roles::{Acting, Asker, DeclaredGroups, Groups, Person, Role, RoleGrants};
use ceyx_storage::claim::FoldedName;
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{ContentName, StepWriter};
use ceyx_storage::tree::{HeldTree, NameForm, read_tree};
use ceyx_telemetry::Metrics;
use tokio::sync::Mutex;

use super::{
    FolderActs, FolderReading, Requester, TreeOutcome, TreeRequest, Viewer, Witnesses, read_folder,
    run_tree_act,
};
use store::MemoryStore;

/// The first instant of the tests: 2026-12-18T09:00:00Z.
const START_NANOSECONDS: i128 = 1_797_584_400_000_000_000;

/// The issuer of the people of the tests, invented.
const ISSUER: &str = "https://id.example.test";

/// The depth of folders of the tests, the default of `limits.folder_depth` (CON-17.8).
const LEVELS: usize = 8;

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
struct Lowercase;

impl NameForm for Lowercase {
    fn form(&self, name: &str) -> FoldedName {
        FoldedName::new(&name.to_lowercase()).unwrap()
    }
}

/// No content is condemned.
struct NoneCondemned;

impl CondemnedContent for NoneCondemned {
    fn is_condemned(&self, _: &ContentName) -> Result<bool, Failure> {
        Ok(false)
    }
}

/// A server of the tests over its store in memory.
struct World {
    /// The store.
    store: &'static MemoryStore,
    /// The clock.
    clock: &'static ManualClock,
    /// The writer of steps.
    writer: &'static StepWriter<'static>,
    /// The recorder.
    recorder: &'static Recorder<'static>,
    /// The feed.
    feed: &'static Mutex<FeedWriter<'static>>,
    /// The roles of groups.
    roles: &'static RoleGrants,
    /// The declared groups.
    declared: DeclaredGroups,
}

/// `value`, kept for the whole test.
fn kept<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

impl World {
    /// A server with an empty store.
    async fn new() -> Self {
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
        }
    }

    /// How folders are read.
    fn reading(&self) -> FolderReading<'static> {
        FolderReading {
            store: self.store,
            forms: &Lowercase,
            roles: self.roles,
        }
    }

    /// What the acts need.
    fn acts(&self) -> FolderActs<'static> {
        FolderActs {
            reading: self.reading(),
            writer: self.writer,
            witnesses: Witnesses {
                recorder: self.recorder,
                feed: self.feed,
            },
            condemned: &NoneCondemned,
            levels: LEVELS,
        }
    }

    /// The tree in storage.
    async fn tree(&self) -> HeldTree {
        read_tree(self.store, &Lowercase).await.unwrap()
    }

    /// How many steps the sequence `prefix` has.
    fn steps(&self, sequence: &str) -> usize {
        self.store.count(&format!("{sequence}/"))
    }

    /// Runs `request` for `who`.
    async fn act(&self, who: &Someone, request: TreeRequest) -> Result<TreeOutcome, Failure> {
        run_tree_act(self.acts(), &who.requester(), &request).await
    }

    /// Creates the folder `name` in `parent` as `who`, and answers its `id`.
    async fn create(&self, who: &Someone, parent: Option<&Identifier>, name: &str) -> Identifier {
        let request = TreeRequest::Create {
            parent: parent.cloned(),
            name: name.to_owned(),
        };
        match self.act(who, request).await.unwrap() {
            TreeOutcome::Done(id) => id,
            TreeOutcome::HoldsContent => panic!("not a deletion"),
        }
    }

    /// The folder `id` as `who` reads it.
    async fn read(&self, who: &Someone, id: &Identifier) -> Result<FolderDocument, Failure> {
        read_folder(self.reading(), &who.viewer(), id).await
    }

    /// The state of the folder `id` as an administrator reads it.
    async fn on(&self, id: &Identifier) -> Identity {
        self.read(&Someone::administrator(), id)
            .await
            .unwrap()
            .identity
    }
}

/// The configuration of the tests.
fn configuration() -> Configuration {
    let folder = if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    };
    let text = CONFIGURATION.replace("{FOLDER}", folder);
    read(&text, &Registry::installation_0_3_0()).unwrap()
}

/// A person of the tests: who they are, their role, groups and name.
struct Someone {
    /// The person.
    person: Person,
    /// Their role.
    role: Role,
    /// Their groups.
    groups: Groups,
    /// Their name in `ceyx.person`.
    name: Option<String>,
    /// How they act.
    acting: Acting<'static>,
}

impl Someone {
    /// The person `subject` of `role` in `groups`, named `name`.
    fn new(subject: &str, role: Role, groups: &[&str], name: Option<&str>) -> Self {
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
    fn administrator() -> Self {
        Self::new("ada", Role::Administrator, &["bi-admins"], Some("Ada"))
    }

    /// An author in `groups`.
    fn author(subject: &str, groups: &[&str]) -> Self {
        Self::new(subject, Role::Author, groups, Some("Ana"))
    }

    /// A reader in `groups`.
    fn reader(subject: &str, groups: &[&str]) -> Self {
        Self::new(subject, Role::Reader, groups, Some("Rui"))
    }

    /// Their session.
    fn asker(&self) -> Asker<'_> {
        Asker {
            person: &self.person,
            role: self.role,
            groups: &self.groups,
            acting: self.acting,
        }
    }

    /// Them as a viewer.
    fn viewer(&self) -> Viewer<'_> {
        Viewer {
            asker: self.asker(),
            name: self.name.as_deref(),
        }
    }

    /// Them asking through the browser.
    fn requester(&self) -> Requester<'_> {
        Requester {
            viewer: self.viewer(),
            door: Door::Browser,
            request_id: Uuid::parse("01938f2a-0000-7000-8000-0000000000aa").unwrap(),
        }
    }

    /// Their personal folder's owner.
    fn owner(&self) -> ceyx_storage::tree::FolderOwner {
        ceyx_storage::tree::FolderOwner {
            issuer: self.person.issuer.clone(),
            subject: self.person.subject.clone(),
        }
    }
}

/// The code of `result`'s failure.
fn code<T: std::fmt::Debug>(result: Result<T, Failure>) -> &'static str {
    result.unwrap_err().code_text()
}
