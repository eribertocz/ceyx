//! The acts on the versions of an entry: `publish`, `restore` and `download_definition` of
//! `POST /entries/{entry}/acts` (CON-16.7, CON-62.2, CON-62.4, ROL-5.1, ROL-5.2, EXP-7.11).

use ceyx_activity_log::record::RecordedAct;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{LibraryRequestRequest as Asked, Uuid};
use ceyx_http_server::{Delivery, Download, EventSender, Reply, ReplyBody, Status};
use ceyx_library::entry::ListViewer;
use ceyx_library::version::{
    DefinitionFile, DownloadRequest, VersionAct, VersionRequest, download_definition,
    run_version_act,
};

use super::body::LibraryRequest;
use super::check::DeliveredCheck;
use super::entries::{IndexUses, entry_reply};
use super::person::LibraryPerson;
use super::routes::LibraryRoutes;

/// The media type of a dashboard file (EXP-7.1).
const FILE_MEDIA_TYPE: &str = "application/zip";

/// The most bytes of a file given to the connection at once.
const PIECE_BYTES: usize = 65_536;

/// An act on the versions of an entry, as a body asks it.
pub(super) enum VersionAsked {
    /// `publish` or `restore`.
    Act(VersionAct),
    /// `download_definition`, of the version it names or of the current draft.
    Download(Option<ceyx_contracts::generated::Identity>),
}

impl VersionAsked {
    /// The act of `asked`, `None` when it is not one on the versions.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when a member the schema requires is absent.
    pub(super) fn of(asked: &LibraryRequest) -> Result<Option<Self>, Failure> {
        Ok(Some(match asked.request {
            Asked::Publish => Self::Act(VersionAct::Publish {
                draft: asked.identity("draft")?,
                note: asked.text("note"),
            }),
            Asked::Restore => Self::Act(VersionAct::Restore {
                version: asked.identity("version")?,
            }),
            Asked::DownloadDefinition => Self::Download(
                asked
                    .text("version")
                    .map(|_| asked.identity("version"))
                    .transpose()?,
            ),
            _ => return Ok(None),
        }))
    }

    /// The act of the activity log (CON-15.8).
    const fn recorded(&self) -> RecordedAct {
        match self {
            Self::Act(act) => act.recorded(),
            Self::Download(_) => RecordedAct::DownloadDefinition,
        }
    }
}

/// Sends `bytes` through `sender`, until its answer is closed.
async fn send_file(bytes: Vec<u8>, sender: EventSender) {
    for piece in bytes.chunks(PIECE_BYTES) {
        if sender.send(piece.to_vec()).await == Delivery::Closed {
            return;
        }
    }
}

/// `file`, to be saved and never stored on the way (CON-34.3); `None` should its name not be one of
/// EXP-6.5, which its rule excludes.
pub(super) fn download_of(file: DefinitionFile) -> Option<Download> {
    let bytes = file.bytes;
    Download::named(FILE_MEDIA_TYPE, &file.name, |sender| {
        send_file(bytes, sender)
    })
}

/// The answer 200 with `file` (CON-62.4).
///
/// # Errors
///
/// [`Failure::internal`] should it not be one that can be saved.
fn file_reply(file: DefinitionFile) -> Result<Reply, Failure> {
    let download = download_of(file).ok_or_else(Failure::internal)?;
    Ok(Reply::new(Status::Ok, ReplyBody::Download(download)))
}

impl LibraryRoutes<'_> {
    /// The act `act` of `person` on the versions of `entry`, asked by `asked` in the request
    /// `request_id`. A refusal of a right is recorded before it is answered (CON-15.18).
    ///
    /// # Errors
    ///
    /// The failure of the act, or of its record.
    pub(super) async fn version_act(
        &self,
        person: &LibraryPerson,
        (entry, asked, act): (Identifier, &LibraryRequest, VersionAsked),
        request_id: Uuid,
    ) -> Result<Reply, Failure> {
        let requester = person.requester(request_id);
        let (on, recorded) = (asked.on()?, act.recorded());
        let uses = IndexUses {
            index: self.index,
            freshness: self.freshness,
            viewer: ListViewer::new(person.asker(), self.roles, self.index, self.freshness)?,
        };
        let ports = self.version_ports(person);
        let done = match act {
            VersionAsked::Act(act) => {
                let request = VersionRequest {
                    entry: entry.clone(),
                    on,
                    act,
                };
                let around = (ports, &DeliveredCheck(self.check) as _);
                run_version_act(self.acts(), &requester, &request, &uses, around)
                    .await
                    .map(|after| {
                        self.entry_acted(&after);
                        entry_reply(Status::Ok, &after)
                    })
            }
            VersionAsked::Download(version) => {
                let request = DownloadRequest {
                    entry: entry.clone(),
                    on,
                    version,
                };
                download_definition(self.acts(), &requester, &request, ports)
                    .await
                    .and_then(file_reply)
            }
        };
        match done {
            Ok(reply) => Ok(reply),
            Err(failure) => Err(self
                .refused_on_entry(&requester, recorded, &entry, &uses, failure)
                .await),
        }
    }
}
