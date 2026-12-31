//! The definition of an entry as a file (EXP-7.1, EXP-7.7, EXP-7.11): a ZIP of its documents in
//! canonical form, after Delivery, with the images they name.

use std::io::Cursor;

use ceyx_activity_log::record::{Act, ActedOn, Actor, Change, Ended, RecordedAct};
use ceyx_archive::{Entry, write_archive};
use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    ActivityRecordPersonIdentity, DashboardImage, EntryStateContentName, Identity,
};
use ceyx_roles::Action;
use ceyx_storage::sequence::read_content;
use ceyx_storage::store::{ObjectStore, ReadOutcome};

use super::VersionPorts;
use super::definition::{Definition, content_name, corrupt};
use super::draft::current_draft;
use super::file_name::file_name;
use super::read::{Seen, definition_named, seen};
use crate::entry::record_kind;
use crate::folder::{FolderActs, Requester};

/// The most bytes of an image of a dashboard (CON-2.24), written again when it was imported.
const MOST_IMAGE_BYTES: u64 = 16_000_000;

/// `download_definition` as a caller asks it (CON-62.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadRequest {
    /// The entry.
    pub entry: Identifier,
    /// The state it is made on (CON-16.9).
    pub on: Identity,
    /// The version of the history, `None` for the current draft.
    pub version: Option<Identity>,
}

/// A dashboard file.
#[derive(Clone, PartialEq, Eq)]
pub struct DefinitionFile {
    /// Its name, `.zip` included (EXP-6.5).
    pub name: String,
    /// Its bytes.
    pub bytes: Vec<u8>,
}

/// The bytes of the image `image` of a dashboard, which an import stored under their hash
/// (CON-3.13).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when no content has that hash; the failure of the store.
async fn image_bytes(store: &dyn ObjectStore, image: &DashboardImage) -> Result<Vec<u8>, Failure> {
    let digits = image.hash.as_str().strip_prefix("sha256:");
    let name = content_name(&EntryStateContentName {
        generation: SafeInteger::new(0).ok_or_else(Failure::internal)?,
        sha256: digits.ok_or_else(corrupt)?.to_owned(),
    })?;
    match read_content(store, &name, MOST_IMAGE_BYTES).await? {
        ReadOutcome::Found(bytes) => Ok(bytes),
        ReadOutcome::Absent => Err(corrupt()),
    }
}

/// The members of the file of `definition`, in the order of their names (EXP-7.7). A definition
/// stored links no library panel before 0.15.0 (CON-36.8), so `panels/` holds only one that is
/// itself what is downloaded.
async fn members_of(
    store: &dyn ObjectStore,
    definition: &Definition,
) -> Result<Vec<Entry>, Failure> {
    let bytes = definition.bytes();
    let mut members = match definition {
        Definition::Panel(panel) => vec![Entry {
            name: format!("panels/{}.json", panel.id.as_str()),
            bytes,
        }],
        Definition::Dashboard(dashboard) => {
            let mut members = vec![Entry {
                name: "dashboard.json".to_owned(),
                bytes,
            }];
            for image in dashboard.images.iter().flatten() {
                members.push(Entry {
                    name: format!("images/{}", image.id.as_str()),
                    bytes: image_bytes(store, image).await?,
                });
            }
            members
        }
    };
    members.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(members)
}

/// The definition `request` names of the entry of `seen`, whole, and its identity.
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` for a version that is not of the history (CON-62.7); the failures of the
/// store.
async fn asked(
    store: &dyn ObjectStore,
    seen: &Seen,
    request: &DownloadRequest,
    ports: VersionPorts<'_>,
) -> Result<(Definition, Identity), Failure> {
    if let Some(version) = &request.version {
        let definition = definition_named(store, seen, version).await?;
        return Ok((definition, version.clone()));
    }
    let draft = current_draft(store, &seen.stored.state, ports.edits).await?;
    Ok((draft.definition, draft.identity))
}

/// The record of the download of `version` by `requester` (CON-15.4, CON-15.16).
fn act_of(requester: &Requester<'_>, seen: &Seen, version: Identity) -> Act {
    let person = requester.viewer.asker.person;
    Act {
        act: RecordedAct::DownloadDefinition,
        actor: Actor::Person(ActivityRecordPersonIdentity {
            issuer: person.issuer.clone(),
            subject: person.subject.clone(),
        }),
        door: requester.door.clone(),
        object: Some(ActedOn::Item {
            kind: record_kind(&seen.stored.state),
            id: seen.stored.state.id.as_str().to_owned(),
            version: Some(version),
        }),
        change: Change::default(),
        request_id: requester.request_id.clone(),
    }
}

/// The file of the definition `request` names, for `requester` (EXP-7.1, EXP-7.11): after Delivery
/// with their catalog, so that it tells nothing the screen would not (CON-1.25), and recorded done
/// before it is answered (CON-15.4). The entry is not changed. The same version, person and catalog
/// give the same bytes (ENG-4.1).
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` for an entry the person may not see or a version that is not of its history;
/// `CYX_LIB_STATE_CHANGED` when the entry changed; `CYX_LIB_NOT_ALLOWED` without
/// `download_definition`; `CYX_LIB_WRONG_STATE` in the trash bin; `CYX_ACT_UNAVAILABLE` when the
/// record cannot be written; the failure of asking for the catalog; the failures of the store.
pub async fn download_definition(
    acts: FolderActs<'_>,
    requester: &Requester<'_>,
    request: &DownloadRequest,
    ports: VersionPorts<'_>,
) -> Result<DefinitionFile, Failure> {
    let store = acts.reading.store;
    let tree = acts.reading.tree().await?;
    let seen = seen(acts.reading, &requester.viewer, &tree, &request.entry).await?;
    if seen.stored.identity != request.on {
        return Err(Failure::new(ErrorCode::LIB_STATE_CHANGED));
    }
    if !seen.in_trash && !seen.may.contains(Action::DownloadDefinition) {
        return Err(Failure::new(ErrorCode::LIB_NOT_ALLOWED));
    }
    let (definition, version) = asked(store, &seen, request, ports).await?;
    if seen.in_trash {
        return Err(Failure::new(ErrorCode::LIB_WRONG_STATE));
    }
    let catalog = ports.catalog_of(requester.viewer.asker.person).await?;
    let definition = definition.delivered(catalog.as_deref());
    let members = members_of(store, &definition).await?;
    let written = write_archive(Cursor::new(Vec::new()), &members);
    let bytes = written.map_err(|_| Failure::internal())?.into_inner();
    let act = act_of(requester, &seen, version);
    acts.witnesses.recorder.ended(&act, Ended::Done).await?;
    Ok(DefinitionFile {
        name: format!("{}.zip", file_name(&seen.stored.state.name)),
        bytes,
    })
}
