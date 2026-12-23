//! The groups "Groups used" keeps of a person (CON-67.3), those of `roles.mapping` among them
//! (REL-3.5).

use ceyx_contracts::document::Node;
use ceyx_roles::Groups;

use super::support::{PUBLIC_SERVER, configuration};
use crate::admin::NamedGroups;

#[test]
fn rel_3_5_con_67_3_the_groups_of_the_mapping_come_after_the_lists_and_before_the_shareable() {
    let roles = "\n[roles]\nadministrators = [\"z-admins\"]\nreaders = [\"staff\"]\n\
                 mapping = { zeta = \"reader\", staff = \"author\", Alfa = \"author\" }\n\
                 shareable_groups = [{ group = \"shared\", name = \"Shared\" }, \
                 { group = \"zeta\", name = \"Zeta\" }]\n";
    let named = NamedGroups::from_configuration(&configuration(&format!("{PUBLIC_SERVER}{roles}")));
    let sent = ["shared", "zeta", "Alfa", "staff", "z-admins", "unknown"];
    let sent = sent.map(|group| Node::Text(group.to_owned())).to_vec();
    let used = named.used(&Groups::from_claim(Some(&Node::List(sent))));
    assert_eq!(used, ["z-admins", "staff", "Alfa", "zeta", "shared"]);
}
