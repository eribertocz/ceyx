//! The folder document as each person receives it, and its identity (CON-17.5, CON-17.6,
//! CON-17.8, CON-50.1).

use ceyx_contracts::document::{DocumentIdentity, Node, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    FolderAction, FolderContract, FolderDocument, FolderEffectiveGrant, FolderEffectiveGrantLevel,
    FolderGrant, FolderGrantLevel, FolderKind as DocumentKind, FolderPersonIdentity,
    FolderTrashState, Identity, write_folder,
};
use ceyx_roles::{Action, Actions, Effective, Grant};
use ceyx_storage::tree::{Folder, FolderKind};

/// The one version of `ceyx.folder` this server writes.
const FOLDER_VERSION: &str = "1.0.0";

/// The fields of `ceyx.folder` that are not part of its identity (CON-50.1).
const NOT_IN_IDENTITY: [&str; 3] = ["effective", "may", "identity"];

/// The grants of the document.
fn grants_of(grants: &[Grant]) -> Result<Vec<FolderGrant>, Failure> {
    grants
        .iter()
        .map(|grant| {
            Some(FolderGrant {
                group: grant.group.clone(),
                level: FolderGrantLevel::from_text(grant.level.name())?,
            })
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(Failure::internal)
}

/// The document of `folder` with `grants`, before what is computed for the person who asks.
fn base_of(folder: &Folder, grants: &[Grant]) -> Result<FolderDocument, Failure> {
    let (kind, owner, grants) = match &folder.kind {
        FolderKind::Shared => (DocumentKind::Shared, None, Some(grants_of(grants)?)),
        FolderKind::Personal { owner, .. } => (
            DocumentKind::Personal,
            Some(FolderPersonIdentity {
                issuer: owner.issuer.clone(),
                subject: owner.subject.clone(),
            }),
            None,
        ),
    };
    Ok(FolderDocument {
        contract: FolderContract::CeyxFolder,
        contract_version: FOLDER_VERSION.to_owned(),
        effective: None,
        grants,
        id: folder.id.clone(),
        identity: Identity::parse(&format!("sha256:{}", "0".repeat(64)))
            .ok_or_else(Failure::internal)?,
        kind,
        may: Vec::new(),
        name: folder.name.clone(),
        owner,
        parent: folder.parent.clone(),
        trash: folder.trash.as_ref().map(|trash| FolderTrashState {
            from: trash.from.clone(),
            since: trash.since.clone(),
            until: trash.until.clone(),
            with: trash.with.clone(),
        }),
    })
}

/// The identity of `folder` with `grants` (CON-1.5, CON-50.1): of the `ceyx.folder` built from
/// its part and its grants, with `grants` whole and without `effective`, `may` and `identity`.
/// Acts name it as `on` (CON-17.8).
///
/// # Errors
///
/// [`Failure::internal`] when the document is not written as an object, which it is.
pub fn folder_identity(folder: &Folder, grants: &[Grant]) -> Result<Identity, Failure> {
    let Node::Object(fields) = write_folder(&base_of(folder, grants)?) else {
        return Err(Failure::internal());
    };
    let kept = Node::Object(
        fields
            .into_iter()
            .filter(|(name, _)| !NOT_IN_IDENTITY.contains(&name.as_str()))
            .collect(),
    );
    let identity = DocumentIdentity::of(&canonical_bytes(&kept), &ceyx_crypto::sha256);
    Identity::parse(identity.as_str()).ok_or_else(Failure::internal)
}

/// The folder `folder` with `grants` and `effective` as the person whose `may` is `may`
/// receives it: `grants` and `effective` only with `grant` (CON-17.6), never on a personal
/// folder (CON-17.5).
///
/// # Errors
///
/// [`Failure::internal`] when a value has no form in the contract, which they all have.
pub fn deliver(
    folder: &Folder,
    grants: &[Grant],
    effective: Option<&Effective>,
    may: &Actions,
) -> Result<FolderDocument, Failure> {
    let mut document = base_of(folder, grants)?;
    document.identity = folder_identity(folder, grants)?;
    document.may = may
        .names()
        .map(FolderAction::from_text)
        .collect::<Option<Vec<_>>>()
        .ok_or_else(Failure::internal)?;
    if may.contains(Action::Grant) && folder.kind == FolderKind::Shared {
        if let Some(effective) = effective {
            let rows = effective.grants().iter().map(|row| {
                Some(FolderEffectiveGrant {
                    from: row.from.clone(),
                    group: row.group.clone(),
                    level: FolderEffectiveGrantLevel::from_text(row.level.name())?,
                })
            });
            document.effective = Some(
                rows.collect::<Option<Vec<_>>>()
                    .ok_or_else(Failure::internal)?,
            );
        }
    } else {
        document.grants = None;
    }
    Ok(document)
}
