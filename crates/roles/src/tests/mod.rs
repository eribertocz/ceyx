//! The tests of the roles: groups to roles, closed by default, the highest role and the groups
//! claim (ROL-1.1 to ROL-1.4, SGN-6.1 to SGN-6.3); the actions, the levels, `effective` and
//! `may` of 0.3.0 (ROL-2.5, ROL-3, ROL-9, CON-17.1 to CON-17.3).

mod actions;
mod claim;
mod effective;
mod folder_acts;
mod grants;
mod mapping;
mod may;

use ceyx_configuration::{Configuration, Registry, read};
use ceyx_contracts::document::{Identifier, Node};

use crate::{
    Acting, Asker, Effective, FolderGrants, Grant, Groups, Level, Person, Role, RoleGrants,
};

/// The absolute folder of storage, as a TOML literal string.
fn storage_folder() -> &'static str {
    if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    }
}

/// A valid configuration of 0.2.0 whose table `roles` holds `roles`, with the line `keys` of
/// the table `keys`, read against `registry`.
fn configuration(roles: &str, keys: &str, registry: &Registry) -> Configuration {
    let text = format!(
        "[storage]\nfolder = {}\n\n\
         [server]\naddress = \"https://ceyx.example.com\"\n\
         tls_certificate = {{ file = \"/run/ceyx/certificate.pem\" }}\n\
         tls_key = {{ file = \"/run/ceyx/key.pem\" }}\n\n\
         [identity]\nissuer = \"https://id.example.com\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = [{{ env = \"CEYX_SESSION_KEY\" }}]\n{keys}\n\n\
         [accipiter]\nresource = \"https://accipiter.example.com\"\n\n\
         [roles]\n{roles}\n",
        storage_folder()
    );
    read(&text, registry).expect("valid")
}

/// The grants of a valid configuration of 0.2.0 whose table `roles` holds `roles`.
fn grants(roles: &str) -> RoleGrants {
    RoleGrants::from_configuration(&configuration(roles, "", &Registry::installation_0_2_0()))
}

/// A valid configuration of 0.3.0 whose table `roles` holds `roles`.
fn configuration_0_3_0(roles: &str) -> Configuration {
    configuration(
        roles,
        "signing = [{ file = \"/run/ceyx/signing.pem\" }]",
        &Registry::installation_0_3_0(),
    )
}

/// The grants of a valid configuration of 0.4.0 whose table `roles` holds `roles`.
fn grants_0_4_0(roles: &str) -> RoleGrants {
    let text = format!(
        "[storage]\nfolder = {}\n\n\
         [server]\naddress = \"https://ceyx.example.com\"\n\
         tls_certificate = {{ file = \"/run/ceyx/certificate.pem\" }}\n\
         tls_key = {{ file = \"/run/ceyx/key.pem\" }}\n\n\
         [[identity.issuers]]\nid = \"people\"\nissuer = \"https://id.example.com\"\n\
         client_id = \"ceyx\"\nclient_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = {{ env = \"CEYX_SESSION_KEY\" }}\n\
         signing = {{ env = \"CEYX_SIGNING_KEY\" }}\n\n\
         [accipiter]\naddress = \"https://accipiter.example.com\"\n\n\
         [roles]\n{roles}\n",
        storage_folder()
    );
    RoleGrants::from_configuration(&read(&text, &Registry::installation_0_4_0()).expect("valid"))
}

/// The roles of the tests of 0.3.0: `bi-admins` administrators, `bi-authors` and `sales`
/// authors, `bi-readers` and `viewers` readers; `viewers` is also given Author.
const ROLES: &str = "administrators = [\"bi-admins\"]\n\
                     authors = [\"bi-authors\", \"sales\", \"viewers\"]\n\
                     readers = [\"bi-readers\", \"viewers\"]";

/// The grants of [`ROLES`].
fn roles() -> RoleGrants {
    grants(ROLES)
}

/// The identifier `text`.
fn id(text: &str) -> Identifier {
    Identifier::parse(text).expect("an identifier")
}

/// The grant of `level` to `group`.
fn grant(group: &str, level: Level) -> Grant {
    Grant {
        group: group.to_owned(),
        level,
    }
}

/// The access of a folder that alone gives `grants`.
fn alone(folder: &Identifier, grants: &[Grant]) -> Effective {
    Effective::of(&[FolderGrants { id: folder, grants }], &roles())
}

/// The person of `subject`.
fn person(subject: &str) -> Person {
    Person {
        issuer: "https://id.example.com".to_owned(),
        subject: subject.to_owned(),
    }
}

/// A person's session in the browser.
fn asker<'a>(person: &'a Person, role: Role, groups: &'a Groups) -> Asker<'a> {
    Asker {
        person,
        role,
        groups,
        acting: Acting::Person,
    }
}

/// The groups of a claim that lists `groups`.
fn groups(groups: &[&str]) -> Groups {
    let claim = Node::List(
        groups
            .iter()
            .map(|group| Node::Text((*group).to_owned()))
            .collect(),
    );
    Groups::from_claim(Some(&claim))
}
