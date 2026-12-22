//! The people of the sessions as the library and Administration ask for them (ROL-10.5,
//! CON-67.2, SGN-4.10): the live sessions of a person, the end of one, and the new owner of a
//! personal folder with the role of their newest session.

use std::time::Duration;

use ceyx_clock_and_randomness::ManualClock;
use ceyx_index::library::Freshness;
use ceyx_index::session::SessionPerson;
use ceyx_roles::Role;
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::tree::FolderOwner;
use ceyx_web_door::admin::AdminSessions;
use ceyx_web_door::library::LibrarySessions;

use super::folder;
use super::library::{block_on, server};
use crate::server::handlers::ServerPorts;
use crate::server::rounds::follow_feeds;

/// The table that makes the person of the tests an administrator.
const ADMINISTRATORS: &str = "\n[roles]\nadministrators = [\"bi-authors\"]\n";

/// A day, past the longest idle time of a session (SGN-4.3).
const A_DAY: Duration = Duration::from_hours(24);

/// The person of the live sessions named `provider-session-1`.
fn person(ports: &ServerPorts) -> SessionPerson {
    let shared = ports.0;
    let sequence = shared.index.of_sid("provider-session-1").unwrap().remove(0);
    shared.index.entry(&sequence).unwrap().unwrap().person
}

/// `person` as the owner of a folder.
fn owner(person: &SessionPerson) -> FolderOwner {
    FolderOwner {
        issuer: person.issuer().to_owned(),
        subject: person.subject().to_owned(),
    }
}

#[test]
fn rol_10_5_the_new_owner_has_the_role_of_their_live_session_and_nobody_else_is_one() {
    let (server, _) = server(&folder("asker-owner"), ADMINISTRATORS, true);
    let ports = ServerPorts(server.shared);
    let person = person(&ports);
    block_on(async {
        let found = ports.new_owner(&owner(&person)).await.unwrap().unwrap();
        assert_eq!(
            (found.owner, found.role),
            (owner(&person), Role::Administrator)
        );
        let nobody = FolderOwner {
            issuer: person.issuer().to_owned(),
            subject: "nobody".to_owned(),
        };
        assert!(ports.new_owner(&nobody).await.unwrap().is_none());
        ManualClock::advance(&server.clock, A_DAY);
        let ended = ports.new_owner(&owner(&person)).await.unwrap();
        assert!(
            ended.is_none(),
            "a session that ended by time gives no role"
        );
    });
}

#[test]
fn con_67_2_sgn_4_10_a_session_ended_by_an_administrator_is_live_no_more() {
    let (server, _) = server(&folder("asker-end"), ADMINISTRATORS, true);
    let ports = ServerPorts(server.shared);
    let person = person(&ports);
    block_on(async {
        tokio::spawn(follow_feeds(server.shared, false));
        server.round().await;
        let live = ports.live_sessions(&person).await.unwrap();
        assert_eq!(live.len(), 1);
        assert!(ports.end_session(&live[0].sequence).await.unwrap());
        assert!(ports.live_sessions(&person).await.unwrap().is_empty());
        assert!(!ports.end_session(&live[0].sequence).await.unwrap());
        let folders = SequenceName::new("folders").unwrap();
        assert!(!ports.is_unsettled(&folders));
    });
}
