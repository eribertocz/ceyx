//! The three sources of the credentials of the store (STO-4.7, CFG-5.5).

use super::instance_role::InstanceRole;
use super::static_keys::StaticKeys;
use super::web_identity::WebIdentity;

/// Where the store takes its credentials from (CFG-5.5). Its `Debug` shows no value.
#[derive(Debug)]
pub enum CredentialSource {
    /// Static keys, from a file or the environment (STO-4.17).
    StaticKeys(StaticKeys),
    /// A web identity token file, exchanged at the token service (STO-4.20).
    WebIdentity(WebIdentity),
    /// The role endpoint of the container or the instance (STO-4.21).
    InstanceRole(InstanceRole),
}
