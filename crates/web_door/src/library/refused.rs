//! The record of a refused act of the library (CON-15.9, CON-15.18): an act on an entry or a
//! folder, a `create_folder` or an `import` the person has no right to, recorded `refused` with
//! its code before it is answered. What is tried is no act and is not recorded (CON-63.1).

use ceyx_activity_log::record::{Act, ActedOn, Actor, Change, RecordedAct};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    ActivityRecordActedOnKind, ActivityRecordPersonIdentity, LibraryRequestRequest as Asked,
};
use ceyx_library::entry::{PanelUses, read_entry_for};
use ceyx_library::folder::Requester;

use super::person::ActedOn as WhereActed;
use super::routes::LibraryRoutes;

/// The refusals of a right (CON-15.18). Any other failure of an act refuses none.
const REFUSALS: [ErrorCode; 3] = [
    ErrorCode::LIB_NOT_ALLOWED,
    ErrorCode::LIB_NOT_FOUND,
    ErrorCode::LIB_PROGRAM_NOT_ALLOWED,
];

/// The act of the activity log a request on a folder asks (CON-15.8); `None` for any other.
pub(super) const fn folder_act_recorded(asked: Asked) -> Option<RecordedAct> {
    Some(match asked {
        Asked::RenameFolder => RecordedAct::RenameFolder,
        Asked::MoveFolder => RecordedAct::MoveFolder,
        Asked::DeleteFolder => RecordedAct::DeleteFolder,
        Asked::RecoverFolder => RecordedAct::RecoverFolder,
        Asked::SetGrants => RecordedAct::SetGrants,
        Asked::ReassignPersonalFolder => RecordedAct::ReassignPersonalFolder,
        _ => return None,
    })
}

impl LibraryRoutes<'_> {
    /// What `act` of `requester` in or on the folder `folder` answers when it failed with
    /// `failure`: recorded first when it refuses a right, with that folder as its object, or
    /// none when the request names none (CON-15.18). It is `failure`, or the failure of the
    /// record, which an act never outruns (CON-15.4).
    pub(super) async fn refused_in_folder(
        &self,
        requester: &Requester<'_>,
        act: RecordedAct,
        folder: Option<&Identifier>,
        failure: Failure,
    ) -> Failure {
        if !is_refusal(&failure) {
            // An act that failed later may have stored the person's own folder (ROL-10.1).
            self.sessions.acted(WhereActed::Folders);
            return failure;
        }
        let object = folder.map(|id| object_of(ActivityRecordActedOnKind::Folder, id));
        self.record_refusal(requester, act, object, failure).await
    }

    /// As [`LibraryRoutes::refused_in_folder`], for an act on the entry `entry`: its kind is
    /// the entry's when the person may view it, as `uses` lets it be read, and always
    /// `dashboard` with `CYX_LIB_NOT_FOUND`, so that the record tells nothing of an item hidden
    /// from them (PRI-8).
    pub(super) async fn refused_on_entry(
        &self,
        requester: &Requester<'_>,
        act: RecordedAct,
        entry: &Identifier,
        uses: &(dyn PanelUses + Sync),
        failure: Failure,
    ) -> Failure {
        if !is_refusal(&failure) {
            if act == RecordedAct::Move {
                self.sessions.acted(WhereActed::Folders);
            }
            return failure;
        }
        let mut kind = ActivityRecordActedOnKind::Dashboard;
        if failure != Failure::new(ErrorCode::LIB_NOT_FOUND)
            && let Ok(seen) = read_entry_for(self.reading(), &requester.viewer, entry, uses).await
        {
            kind = match seen.kind.as_str() {
                "pattern" => ActivityRecordActedOnKind::Pattern,
                "library_panel" => ActivityRecordActedOnKind::LibraryPanel,
                _ => kind,
            };
        }
        let object = Some(object_of(kind, entry));
        self.record_refusal(requester, act, object, failure).await
    }

    /// Records `act` of `requester` on `object` refused with `refusal`, and answers `refusal`,
    /// or the failure of the record.
    async fn record_refusal(
        &self,
        requester: &Requester<'_>,
        act: RecordedAct,
        object: Option<ActedOn>,
        refusal: Failure,
    ) -> Failure {
        let person = requester.viewer.asker.person;
        let act = Act {
            act,
            actor: Actor::Person(ActivityRecordPersonIdentity {
                issuer: person.issuer.clone(),
                subject: person.subject.clone(),
            }),
            door: requester.door.clone(),
            object,
            change: Change::default(),
            request_id: requester.request_id.clone(),
        };
        let recorded = self.recorder.refused(&act, &refusal).await;
        recorded.err().unwrap_or(refusal)
    }
}

/// Whether `failure` refuses a right (CON-15.18).
fn is_refusal(failure: &Failure) -> bool {
    REFUSALS.iter().any(|code| *failure == Failure::new(*code))
}

/// The object of the record: the item `id` of `kind`, without a version.
fn object_of(kind: ActivityRecordActedOnKind, id: &Identifier) -> ActedOn {
    ActedOn::Item {
        kind,
        id: id.as_str().to_owned(),
        version: None,
    }
}
