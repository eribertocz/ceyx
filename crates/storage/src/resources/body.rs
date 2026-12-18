//! The body of a step of the resources sequence, a `ceyx.resources` (CON-47.1), read and
//! written strictly.

use std::fmt::Write as _;

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, ReadDocument,
    SafeInteger, canonical_bytes, read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ResourcesBrand, ResourcesContentName, ResourcesContract, ResourcesDocument, StepBody, StepKind,
    read_resources, write_resources,
};
use ceyx_text::normalization::is_nfc;

use super::{BrandResources, MOST_TYPEFACES};
use crate::sequence::{ContentName, Step};
use crate::store::corrupt;

/// The one version of `ceyx.resources` this server writes and reads.
const BODY_VERSION: &str = "1.0.0";

/// The most bytes of a step, and so of its body (CON-37.6).
const MOST_STEP_BYTES: u64 = 5_000_000;

/// The greatest depth of a step (CON-37.6).
const DEEPEST_STEP: u32 = 32;

/// `bytes` read strictly as a `ceyx.resources` within the limits of a step, or `None`.
fn read_body(bytes: &[u8]) -> Option<ReadDocument> {
    let versions = [ContractVersion::parse(BODY_VERSION)?];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_STEP_BYTES)?,
        depth: MaxDepth::new(DEEPEST_STEP)?,
    };
    read_document(bytes, ContractName::Resources, &versions, limits, &is_nfc).ok()
}

/// The value of the lowercase hexadecimal digit `digit`.
fn hexadecimal(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}

/// The content name `written` holds, or `None`.
fn content_name_of(written: &ResourcesContentName) -> Option<ContentName> {
    let digits = written.sha256.as_bytes();
    let mut digest = [0_u8; 32];
    for (index, byte) in digest.iter_mut().enumerate() {
        *byte =
            hexadecimal(*digits.get(index * 2)?)? * 16 + hexadecimal(*digits.get(index * 2 + 1)?)?;
    }
    let generation = u32::try_from(written.generation.get()).ok()?;
    ContentName::new(digest, generation).ok()
}

/// The content name `name` as written in a body (CON-47.1).
fn written_name(name: &ContentName) -> Option<ResourcesContentName> {
    let mut sha256 = String::new();
    for byte in name.digest() {
        // Writing to a `String` cannot fail.
        let _ = write!(sha256, "{byte:02x}");
    }
    Some(ResourcesContentName {
        generation: SafeInteger::new(i64::from(name.generation()))?,
        sha256,
    })
}

/// The brand the state step `step` of the resources sequence names (CON-47.1).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is not a `state`, or its body is of another contract or
/// fails `ceyx.resources` (CON-47.1).
pub(super) fn brand_of(step: &Step) -> Result<BrandResources, Failure> {
    let document = step.document();
    if document.kind != StepKind::State {
        return Err(corrupt());
    }
    let body = document.body.as_ref().ok_or_else(corrupt)?;
    if body.contract != ContractName::Resources.as_str() {
        return Err(corrupt());
    }
    let read = read_body(&canonical_bytes(&body.as_read)).ok_or_else(corrupt)?;
    let brand = read_resources(&read).map_err(|_| corrupt())?.brand;
    let logo = |written: Option<&ResourcesContentName>| {
        written
            .map(|name| content_name_of(name).ok_or_else(corrupt))
            .transpose()
    };
    Ok(BrandResources {
        logo_light: logo(brand.logo_light.as_ref())?,
        logo_dark: logo(brand.logo_dark.as_ref())?,
        typefaces: brand
            .typefaces
            .iter()
            .map(|name| content_name_of(name).ok_or_else(corrupt))
            .collect::<Result<_, _>>()?,
    })
}

/// The body of a step of the resources sequence naming `brand`: a `ceyx.resources` of version
/// 1.0.0 (CON-47.1).
///
/// # Errors
///
/// [`Failure::internal`] when `brand` holds more than four typeface files, or the body would
/// not read back as a `ceyx.resources`: a defect of the caller.
pub(super) fn resources_body(brand: &BrandResources) -> Result<StepBody, Failure> {
    if brand.typefaces.len() > MOST_TYPEFACES {
        return Err(Failure::internal());
    }
    let logo = |name: Option<&ContentName>| {
        name.map(|name| written_name(name).ok_or_else(Failure::internal))
            .transpose()
    };
    let tree = write_resources(&ResourcesDocument {
        brand: ResourcesBrand {
            logo_dark: logo(brand.logo_dark.as_ref())?,
            logo_light: logo(brand.logo_light.as_ref())?,
            typefaces: brand
                .typefaces
                .iter()
                .map(|name| written_name(name).ok_or_else(Failure::internal))
                .collect::<Result<_, _>>()?,
        },
        contract: ResourcesContract::CeyxResources,
        contract_version: BODY_VERSION.to_owned(),
    });
    let read = read_body(&canonical_bytes(&tree)).ok_or_else(Failure::internal)?;
    read_resources(&read).map_err(|_| Failure::internal())?;
    Ok(StepBody {
        contract: ContractName::Resources.as_str().to_owned(),
        contract_version: BODY_VERSION.to_owned(),
        as_read: tree,
    })
}
