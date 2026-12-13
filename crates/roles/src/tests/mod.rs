//! The tests of the roles of 0.2.0: groups to roles, closed by default, the highest role and
//! the groups claim (ROL-1.1 to ROL-1.4, SGN-6.1 to SGN-6.3).

mod claim;
mod grants;

use ceyx_configuration::{Registry, read};
use ceyx_contracts::document::Node;

use crate::{Groups, RoleGrants};

/// The absolute folder of storage, as a TOML literal string.
fn storage_folder() -> &'static str {
    if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    }
}

/// The grants of a valid configuration of 0.2.0 whose table `roles` holds `roles`.
fn grants(roles: &str) -> RoleGrants {
    let text = format!(
        "[storage]\nfolder = {}\n\n\
         [server]\naddress = \"https://ceyx.example.com\"\n\
         tls_certificate = {{ file = \"/run/ceyx/certificate.pem\" }}\n\
         tls_key = {{ file = \"/run/ceyx/key.pem\" }}\n\n\
         [identity]\nissuer = \"https://id.example.com\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = [{{ env = \"CEYX_SESSION_KEY\" }}]\n\n\
         [accipiter]\nresource = \"https://accipiter.example.com\"\n\n\
         [roles]\n{roles}\n",
        storage_folder()
    );
    let configuration = read(&text, &Registry::installation_0_2_0()).expect("valid");
    RoleGrants::from_configuration(&configuration)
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
