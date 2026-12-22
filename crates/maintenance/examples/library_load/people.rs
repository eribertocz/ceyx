//! The invented people and groups of the data (STO-12.21), and the configuration that gives the
//! groups their roles (CON-17.3).

use ceyx_activity_log::record::Door;
use ceyx_clock_and_randomness::new_identifier;
use ceyx_configuration::{Configuration, Registry, read};
use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Uuid;
use ceyx_library::folder::{Requester, Viewer};
use ceyx_roles::{Acting, Asker, Groups, Person, Role};

use crate::library::LibraryServer;

/// The issuer of the people, invented.
const ISSUER: &str = "https://id.example.test";

/// The groups that take grants on the folders.
pub(crate) const TEAMS: usize = 40;

/// The folder of the storage the configuration names, absolute on the platform. Nothing reads it:
/// a run has its own store.
const FOLDER: &str = if cfg!(windows) {
    r"C:\srv\ceyx"
} else {
    "/srv/ceyx"
};

/// The configuration of a server of the library but its storage and its shareable groups:
/// `admins` administrators, `authors` authors, `staff` readers.
const CONFIGURATION: &str = "[server]\naddress = \"https://ceyx.example.com\"\n\
     tls_certificate = { file = \"/run/ceyx/certificate.pem\" }\n\
     tls_key = { file = \"/run/ceyx/key.pem\" }\n\n\
     [identity]\nissuer = \"https://id.example.com\"\nclient_id = \"ceyx\"\n\
     client_secret = { env = \"CEYX_CLIENT_SECRET\" }\n\n\
     [keys]\nsessions = [{ env = \"CEYX_SESSION_KEY\" }]\n\
     signing = [{ file = \"/run/ceyx/signing.pem\" }]\n\n\
     [accipiter]\nresource = \"https://accipiter.example.com\"\n\n\
     [roles]\nadministrators = [\"admins\"]\nauthors = [\"authors\"]\nreaders = [\"staff\"]\n";

/// The name of the group `number`.
pub(crate) fn team(number: usize) -> String {
    format!("team-{number:02}")
}

/// The configuration of a server of the library.
///
/// # Errors
///
/// `CYX_ADM_CONFIG_INVALID` when it does not read.
pub(crate) fn configuration() -> Result<Configuration, Failure> {
    let groups: Vec<String> = (0..TEAMS)
        .map(|number| {
            format!(
                "{{ group = \"{}\", name = \"Team {number:02}\" }}",
                team(number)
            )
        })
        .collect();
    let text = format!(
        "[storage]\nfolder = '{FOLDER}'\n\n{CONFIGURATION}shareable_groups = [{}]\n",
        groups.join(", ")
    );
    read(&text, &Registry::installation_0_3_0())
        .map_err(|_| Failure::new(ErrorCode::ADM_CONFIG_INVALID))
}

/// An invented person with a session.
pub(crate) struct Someone {
    /// The person.
    person: Person,
    /// Their role.
    role: Role,
    /// Their groups.
    groups: Groups,
    /// Their name.
    name: String,
}

impl Someone {
    /// The person `subject` of `role`, in `groups`.
    pub(crate) fn new(subject: &str, role: Role, groups: &[String]) -> Self {
        let claim = Node::List(groups.iter().cloned().map(Node::Text).collect());
        Self {
            person: Person {
                issuer: ISSUER.to_owned(),
                subject: subject.to_owned(),
            },
            role,
            groups: Groups::from_claim(Some(&claim)),
            name: format!("Person {subject}"),
        }
    }

    /// The administrator who makes the folders.
    pub(crate) fn administrator() -> Self {
        Self::new("ada", Role::Administrator, &["admins".to_owned()])
    }

    /// The author `number`, who has a personal folder.
    pub(crate) fn author(number: usize) -> Self {
        Self::new(
            &format!("author-{number:03}"),
            Role::Author,
            &["authors".to_owned()],
        )
    }

    /// The person.
    pub(crate) const fn person(&self) -> &Person {
        &self.person
    }

    /// Their session.
    pub(crate) const fn asker(&self) -> Asker<'_> {
        Asker {
            person: &self.person,
            role: self.role,
            groups: &self.groups,
            acting: Acting::Person,
        }
    }

    /// Them asking `server` through the browser.
    ///
    /// # Errors
    ///
    /// The failure of the identifier of the request.
    pub(crate) fn requester(&self, server: &LibraryServer) -> Result<Requester<'_>, Failure> {
        let request = new_identifier(server.writer.clock, server.writer.randomness)?;
        Ok(Requester {
            viewer: Viewer {
                asker: self.asker(),
                name: Some(&self.name),
            },
            door: Door::Browser,
            request_id: Uuid::parse(&request.hyphenated().to_string())
                .ok_or_else(Failure::internal)?,
        })
    }
}
