//! The references an imported dashboard holds to itself, checked, and what the draft takes of
//! the file: its library panels as copies and its images written again (EXP-7.4, EXP-7.7,
//! EXP-7.10, CON-3.13). Nothing of the model is checked.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use ceyx_contracts::document::{Identifier, JsonPointer, Node, SafeInteger, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    DashboardDocument, DashboardImage, DashboardImageMediaType, DashboardLinkedPanel,
    DashboardPanel, Identity, PanelDocument,
};
use ceyx_images::clean_dashboard_image;

use super::file::{DASHBOARD_MEMBER, Members, panel_of};
use super::refusal::{ImportFailure, invalid_at, too_large};

/// The most bytes of all the images of a file together (EXP-7.4, CON-2.24).
const MOST_IMAGE_BYTES: usize = 16_000_000;

/// An image of the draft: its bytes written again, stored under their hash (CON-3.13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DraftImage {
    /// The bytes.
    pub(super) bytes: Vec<u8>,
}

/// The place `tokens` inside `dashboard.json`.
fn at(tokens: &[&str]) -> JsonPointer {
    tokens.iter().fold(
        JsonPointer::root().property(DASHBOARD_MEMBER),
        |pointer, token| pointer.property(token),
    )
}

/// The member `name` of the object `node`, if it is an object that has it.
fn member<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    let Node::Object(members) = node else {
        return None;
    };
    members
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

/// `node`, an object, with the member `name` set to `value`, added at the end when absent.
fn with_member(node: &Node, name: &str, value: Node) -> Node {
    let Node::Object(members) = node else {
        return node.clone();
    };
    let mut members = members.clone();
    match members.iter_mut().find(|(key, _)| key == name) {
        Some((_, held)) => *held = value,
        None => members.push((name.to_owned(), value)),
    }
    Node::Object(members)
}

/// The copy of the library panel `panel` that replaces the link `link` in the draft: the `id`
/// of the link, and its `title` when it gives one (EXP-7.7, CON-2.15).
fn copy_of(link: &DashboardLinkedPanel, panel: PanelDocument) -> PanelDocument {
    let mut node = with_member(
        &panel.as_read,
        "id",
        Node::Text(link.id.as_str().to_owned()),
    );
    if let Some(title) = &link.title {
        node = with_member(&node, "title", Node::Text(title.clone()));
    }
    PanelDocument {
        id: link.id.clone(),
        as_read: node,
        ..panel
    }
}

/// Replaces each link of `dashboard` to a library panel by a copy of its `panels/<id>.json`
/// (EXP-7.7). In 0.3.0 the import creates no library panel entry.
///
/// # Errors
///
/// `CYX_EXP_IMPORT_INVALID` at the link when its member is missing, or inside the member at its
/// first finding (EXP-7.10).
pub(super) fn copy_panels(
    dashboard: &mut DashboardDocument,
    members: &Members,
) -> Result<(), ImportFailure> {
    for (index, panel) in dashboard.panels.iter_mut().enumerate() {
        if let DashboardPanel::LinkedPanel(link) = panel {
            let place = at(&["panels", &index.to_string(), "library"]);
            let copied = copy_of(link, panel_of(members, link.id.as_str(), &place)?);
            *panel = DashboardPanel::CeyxPanel(Box::new(copied));
        }
    }
    Ok(())
}

/// The `id` of `panel`.
const fn panel_id(panel: &DashboardPanel) -> &Identifier {
    match panel {
        DashboardPanel::LinkedPanel(link) => &link.id,
        DashboardPanel::CeyxPanel(panel) => &panel.id,
    }
}

/// Checks that every placement of every tab names a panel of the dashboard (EXP-7.10).
///
/// # Errors
///
/// `CYX_EXP_IMPORT_INVALID` at the first placement that names none.
pub(super) fn check_placements(dashboard: &DashboardDocument) -> Result<(), ImportFailure> {
    let panels: BTreeSet<&str> = dashboard
        .panels
        .iter()
        .map(|panel| panel_id(panel).as_str())
        .collect();
    for (tab, held) in dashboard.tabs.iter().enumerate() {
        for (index, placement) in held.placements.iter().flatten().enumerate() {
            if !panels.contains(placement.panel.as_str()) {
                let place = at(&[
                    "tabs",
                    &tab.to_string(),
                    "placements",
                    &index.to_string(),
                    "panel",
                ]);
                return Err(invalid_at(Some(place)));
            }
        }
    }
    Ok(())
}

/// Checks that every image panel names an image of the dashboard (EXP-7.10, CON-3.13).
///
/// # Errors
///
/// `CYX_EXP_IMPORT_INVALID` at the first image panel that names none.
pub(super) fn check_image_panels(dashboard: &DashboardDocument) -> Result<(), ImportFailure> {
    let images: BTreeSet<&str> = dashboard
        .images
        .iter()
        .flatten()
        .map(|image| image.id.as_str())
        .collect();
    for (index, panel) in dashboard.panels.iter().enumerate() {
        let DashboardPanel::CeyxPanel(panel) = panel else {
            continue;
        };
        if panel.r#type.as_str() != "image" {
            continue;
        }
        let named = member(&panel.as_read, "image");
        if !matches!(named, Some(Node::Text(image)) if images.contains(image.as_str())) {
            return Err(invalid_at(Some(at(&[
                "panels",
                &index.to_string(),
                "image",
            ]))));
        }
    }
    Ok(())
}

/// `digest` in 64 lowercase hexadecimal digits.
pub(super) fn hexadecimal(digest: [u8; 32]) -> Result<String, Failure> {
    let mut text = String::with_capacity(64);
    for byte in digest {
        write!(text, "{byte:02x}").map_err(|_| Failure::internal())?;
    }
    Ok(text)
}

/// The identity of `bytes`: `sha256:` and their digest (CON-1.23).
fn identity_of(bytes: &[u8]) -> Result<Identity, Failure> {
    let digest = hexadecimal(ceyx_crypto::sha256(bytes))?;
    Identity::parse(&format!("sha256:{digest}")).ok_or_else(Failure::internal)
}

/// `image` as the dashboard names it after `cleaned`, its bytes written again.
fn renamed_image(
    image: &DashboardImage,
    cleaned: &ceyx_images::DashboardImage,
) -> Result<DashboardImage, Failure> {
    let side = |pixels: u32| SafeInteger::new(i64::from(pixels)).ok_or_else(Failure::internal);
    Ok(DashboardImage {
        hash: identity_of(&cleaned.file)?,
        height: side(cleaned.height)?,
        id: image.id.clone(),
        media_type: DashboardImageMediaType::from_text(cleaned.media_type.as_str())
            .ok_or_else(Failure::internal)?,
        width: side(cleaned.width)?,
    })
}

/// Decodes each image the dashboard names from its `images/<id>`, one at a time, and writes it
/// again (EXP-7.4, CON-3.13); the dashboard then names the new bytes.
///
/// # Errors
///
/// `CYX_EXP_IMPORT_INVALID` at the image when its member is missing or is not an image;
/// `CYX_EXP_IMPORT_TOO_LARGE` over a limit of CON-2.24 or the 16 MB of all the images.
pub(super) fn clean_images(
    dashboard: &mut DashboardDocument,
    members: &Members,
) -> Result<Vec<DraftImage>, ImportFailure> {
    let mut cleaned = Vec::new();
    let mut total = 0_usize;
    for (index, image) in dashboard.images.iter_mut().flatten().enumerate() {
        let place = at(&["images", &index.to_string(), "id"]);
        let bytes = members
            .get(&format!("images/{}", image.id.as_str()))
            .ok_or_else(|| invalid_at(Some(place.clone())))?;
        total = total.saturating_add(bytes.len());
        if total > MOST_IMAGE_BYTES {
            return Err(too_large());
        }
        let clean = clean_dashboard_image(bytes).map_err(|failure| {
            if failure.code_text() == "CYX_CON_IMAGE_TOO_LARGE" {
                too_large()
            } else {
                invalid_at(Some(place.clone()))
            }
        })?;
        *image = renamed_image(image, &clean)?;
        cleaned.push(DraftImage { bytes: clean.file });
    }
    Ok(cleaned)
}

/// The canonical bytes of `dashboard`, as the first version of the draft stores them.
pub(super) fn dashboard_bytes(dashboard: &DashboardDocument) -> Vec<u8> {
    canonical_bytes(&ceyx_contracts::generated::write_dashboard(dashboard))
}

/// The dashboard of the file `members`, checked, its links to library panels replaced by
/// copies and its images written again (EXP-7.7, EXP-7.10).
///
/// # Errors
///
/// As [`super::file::dashboard_of`], [`copy_panels`], [`check_placements`],
/// [`check_image_panels`] and [`clean_images`].
pub(super) fn checked_draft(
    members: &Members,
) -> Result<(DashboardDocument, Vec<DraftImage>), ImportFailure> {
    let mut dashboard = super::file::dashboard_of(members)?;
    copy_panels(&mut dashboard, members)?;
    check_placements(&dashboard)?;
    check_image_panels(&dashboard)?;
    let images = clean_images(&mut dashboard, members)?;
    Ok((dashboard, images))
}
