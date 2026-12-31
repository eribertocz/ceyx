//! An act as its module gives it to the recorder: what was done, by whom, through which door and
//! on what (CON-15.7, CON-15.8, CON-15.16, CON-15.17).

use ceyx_contracts::document::Node;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordActedOn, ActivityRecordActedOnKind, ActivityRecordActing,
    ActivityRecordActingCommand, ActivityRecordActingKind, ActivityRecordDoor,
    ActivityRecordPersonIdentity, Uuid,
};

/// The most characters of the client name of a program (CON-15.7).
const LONGEST_PROGRAM: usize = 200;

/// An act of 0.5.0 that a module records (CON-15.8, CON-15.17). The records of the log itself
/// (`chain_opened`, `chain_closed`, `day_closed`, `records_removed`) and `refusals_summed` are
/// written by this module, never given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedAct {
    /// `sign_in`.
    SignIn,
    /// `sign_out`.
    SignOut,
    /// `sessions_ended`.
    SessionsEnded,
    /// `forget_person`.
    ForgetPerson,
    /// `import`.
    Import,
    /// `rename`.
    Rename,
    /// `set_tags`.
    SetTags,
    /// `move`.
    Move,
    /// `delete`.
    Delete,
    /// `recover`.
    Recover,
    /// `endorse`.
    Endorse,
    /// `remove_endorsement`.
    RemoveEndorsement,
    /// `create_folder`.
    CreateFolder,
    /// `rename_folder`.
    RenameFolder,
    /// `move_folder`.
    MoveFolder,
    /// `delete_folder`.
    DeleteFolder,
    /// `recover_folder`.
    RecoverFolder,
    /// `set_grants`.
    SetGrants,
    /// `reassign_personal_folder`.
    ReassignPersonalFolder,
    /// `delete_library_panel`: the act `delete` of a library panel (CON-15.17).
    DeleteLibraryPanel,
    /// `publish`.
    Publish,
    /// `restore`.
    Restore,
    /// `download_definition`.
    DownloadDefinition,
}

impl RecordedAct {
    /// Every act of 0.5.0 a module records.
    pub const ALL: [Self; 23] = [
        Self::SignIn,
        Self::SignOut,
        Self::SessionsEnded,
        Self::ForgetPerson,
        Self::Import,
        Self::Rename,
        Self::SetTags,
        Self::Move,
        Self::Delete,
        Self::Recover,
        Self::Endorse,
        Self::RemoveEndorsement,
        Self::CreateFolder,
        Self::RenameFolder,
        Self::MoveFolder,
        Self::DeleteFolder,
        Self::RecoverFolder,
        Self::SetGrants,
        Self::ReassignPersonalFolder,
        Self::DeleteLibraryPanel,
        Self::Publish,
        Self::Restore,
        Self::DownloadDefinition,
    ];

    /// The name of the act in the record (CON-15.8).
    #[must_use]
    pub const fn act(self) -> ActivityRecordAct {
        match self {
            Self::SignIn => ActivityRecordAct::SignIn,
            Self::SignOut => ActivityRecordAct::SignOut,
            Self::SessionsEnded => ActivityRecordAct::SessionsEnded,
            Self::ForgetPerson => ActivityRecordAct::ForgetPerson,
            Self::Import => ActivityRecordAct::Import,
            Self::Rename => ActivityRecordAct::Rename,
            Self::SetTags => ActivityRecordAct::SetTags,
            Self::Move => ActivityRecordAct::Move,
            Self::Delete => ActivityRecordAct::Delete,
            Self::Recover => ActivityRecordAct::Recover,
            Self::Endorse => ActivityRecordAct::Endorse,
            Self::RemoveEndorsement => ActivityRecordAct::RemoveEndorsement,
            Self::CreateFolder => ActivityRecordAct::CreateFolder,
            Self::RenameFolder => ActivityRecordAct::RenameFolder,
            Self::MoveFolder => ActivityRecordAct::MoveFolder,
            Self::DeleteFolder => ActivityRecordAct::DeleteFolder,
            Self::RecoverFolder => ActivityRecordAct::RecoverFolder,
            Self::SetGrants => ActivityRecordAct::SetGrants,
            Self::ReassignPersonalFolder => ActivityRecordAct::ReassignPersonalFolder,
            Self::DeleteLibraryPanel => ActivityRecordAct::DeleteLibraryPanel,
            Self::Publish => ActivityRecordAct::Publish,
            Self::Restore => ActivityRecordAct::Restore,
            Self::DownloadDefinition => ActivityRecordAct::DownloadDefinition,
        }
    }

    /// Whether the act changes a stored item by a step that names its record, so that it is
    /// recorded `attempted` before it is done (CON-15.4). `sign_in`, `sign_out`,
    /// `sessions_ended` and `download_definition` have no item step: they are written once with
    /// their final outcome.
    #[must_use]
    pub const fn has_item_step(self) -> bool {
        !matches!(
            self,
            Self::SignIn | Self::SignOut | Self::SessionsEnded | Self::DownloadDefinition
        )
    }
}

/// The client name of the token of a program, 1 to 200 characters (CON-15.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramName(String);

impl ProgramName {
    /// The name `text`, or `None` when it is empty or longer than 200 characters.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let length = text.chars().count();
        (1..=LONGEST_PROGRAM)
            .contains(&length)
            .then(|| Self(text.to_owned()))
    }
}

/// The door an act came through (CON-15.7): a program names its client.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Door {
    /// The browser application.
    Browser,
    /// The program door, with the client name of its token.
    Program(ProgramName),
    /// The MCP door, with the client name of its token.
    Mcp(ProgramName),
    /// A command of ADM-7.
    Command,
    /// The server itself, as a sign-out the identity provider asks (CON-15.4).
    Server,
}

impl Door {
    /// The door and the `program` of the record.
    pub(crate) fn fields(&self) -> (ActivityRecordDoor, Option<String>) {
        match self {
            Self::Browser => (ActivityRecordDoor::Browser, None),
            Self::Program(name) => (ActivityRecordDoor::Program, Some(name.0.clone())),
            Self::Mcp(name) => (ActivityRecordDoor::Mcp, Some(name.0.clone())),
            Self::Command => (ActivityRecordDoor::Command, None),
            Self::Server => (ActivityRecordDoor::Server, None),
        }
    }
}

/// Who did an act (CON-15.7): each kind with its own field and never another's. The public
/// makes no act.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Actor {
    /// A person, by the identity provider's stable identifier (CON-16.23).
    Person(ActivityRecordPersonIdentity),
    /// A command of ADM-7 that writes.
    Operator(ActivityRecordActingCommand),
    /// A server, by its feed identity (STO-3.7).
    System(Uuid),
}

impl Actor {
    /// The `actor` of the record.
    pub(crate) fn acting(&self) -> ActivityRecordActing {
        let (kind, person, command, server) = match self {
            Self::Person(person) => (
                ActivityRecordActingKind::Person,
                Some(person.clone()),
                None,
                None,
            ),
            Self::Operator(command) => (
                ActivityRecordActingKind::Operator,
                None,
                Some(*command),
                None,
            ),
            Self::System(server) => (
                ActivityRecordActingKind::System,
                None,
                None,
                Some(server.clone()),
            ),
        };
        ActivityRecordActing {
            command,
            kind,
            person,
            server,
        }
    }
}

/// What an act changed (CON-15.16), as data of the contracts: never a secret or a hash of one.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Change {
    /// What it was before, when CON-15.16 gives it.
    pub before: Option<Node>,
    /// What it is after, when CON-15.16 gives it.
    pub after: Option<Node>,
}

/// The object an act was made on (CON-15.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActedOn {
    /// An item of kind `kind` with its identifier as text, 1 to 512 characters, and the
    /// identity it was made on, when the item has versions.
    Item {
        /// The kind; never `person`.
        kind: ActivityRecordActedOnKind,
        /// The identifier.
        id: String,
        /// The identity the act was made on.
        version: Option<ceyx_contracts::generated::Identity>,
    },
    /// A person (CON-16.23).
    Person(ActivityRecordPersonIdentity),
}

impl ActedOn {
    /// The `object` of the record.
    pub(crate) fn object(&self) -> ActivityRecordActedOn {
        match self {
            Self::Item { kind, id, version } => ActivityRecordActedOn {
                id: Some(id.clone()),
                kind: *kind,
                person: None,
                version: version.clone(),
            },
            Self::Person(person) => ActivityRecordActedOn {
                id: None,
                kind: ActivityRecordActedOnKind::Person,
                person: Some(person.clone()),
                version: None,
            },
        }
    }
}

/// An act, as its module gives it to the recorder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Act {
    /// What was done.
    pub act: RecordedAct,
    /// Who did it.
    pub actor: Actor,
    /// Through which door.
    pub door: Door,
    /// On what, for acts on an item.
    pub object: Option<ActedOn>,
    /// What changed (CON-15.16).
    pub change: Change,
    /// The request, to find its technical detail (ERR-6.1).
    pub request_id: Uuid,
}

impl Act {
    /// The act `act` of the person of `issuer` and `subject` through `door`, on nothing, with
    /// nothing changed, in the request `request`.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when `request` is not written as a uuid of the contracts, which its
    /// form excludes.
    pub fn of_person(
        act: RecordedAct,
        issuer: &str,
        subject: &str,
        door: Door,
        request: uuid::Uuid,
    ) -> Result<Self, ceyx_contracts::error::Failure> {
        let request_id = Uuid::parse(&request.hyphenated().to_string())
            .ok_or_else(ceyx_contracts::error::Failure::internal)?;
        Ok(Self {
            act,
            actor: Actor::Person(ActivityRecordPersonIdentity {
                issuer: issuer.to_owned(),
                subject: subject.to_owned(),
            }),
            door,
            object: None,
            change: Change::default(),
            request_id,
        })
    }
}
