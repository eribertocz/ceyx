//! The brand of the company as the browser receives it (CON-43.2, CON-43.3): its logos, each
//! served by the SHA-256 of its bytes, and the scale of its color.

use std::fmt::Write as _;

use ceyx_configuration::brand::{BrandColor, BrandScale, brand_scale};
use ceyx_http_server::{Caching, ContentPolicy, Reply, ReplyBody, StaticFile, Status};
use ceyx_images::{Logo, LogoFormat};

/// The start of the path of a file of the brand (CON-43.3).
const BRAND_PATH: &str = "/brand/";

/// A file of the brand: its bytes, their identity and their type.
#[derive(Clone, Debug, PartialEq, Eq)]
struct BrandFile {
    /// The 64 lowercase hexadecimal digits of the SHA-256 of the bytes.
    identity: String,
    /// The media type of the file.
    media_type: &'static str,
    /// The bytes served.
    bytes: Vec<u8>,
}

impl BrandFile {
    /// The file of the logo `logo`, written again without metadata (ADM-10.2).
    fn of_logo(logo: &Logo) -> Self {
        let mut identity = String::new();
        for byte in ceyx_crypto::sha256(logo.file()) {
            // Writing to a `String` cannot fail.
            let _ = write!(identity, "{byte:02x}");
        }
        let media_type = match logo.format() {
            LogoFormat::Png => "image/png",
            LogoFormat::Webp => "image/webp",
        };
        Self {
            identity,
            media_type,
            bytes: logo.file().to_vec(),
        }
    }

    /// The path that serves the file: `/brand/{identity}`.
    fn path(&self) -> String {
        format!("{BRAND_PATH}{}", self.identity)
    }
}

/// The brand read when the server starts (ADM-10): what `ceyx.installation` says of it and the
/// files `GET /brand/{identity}` serves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Brand {
    /// The logo of the light themes.
    logo_light: Option<BrandFile>,
    /// The logo of the dark themes.
    logo_dark: Option<BrandFile>,
    /// The scale of the brand color.
    scale: Option<BrandScale>,
}

impl Brand {
    /// The brand of the logos `logo_light` and `logo_dark`, each as `ceyx_images` wrote it
    /// again, and of the color `color`, which the configuration accepted (ADM-2.5); each is
    /// absent when its key is not configured.
    #[must_use]
    pub fn new(
        logo_light: Option<&Logo>,
        logo_dark: Option<&Logo>,
        color: Option<BrandColor>,
    ) -> Self {
        Self {
            logo_light: logo_light.map(BrandFile::of_logo),
            logo_dark: logo_dark.map(BrandFile::of_logo),
            scale: color.map(brand_scale),
        }
    }

    /// The brand of an installation with no table `brand`: Ceyx has its own look.
    #[must_use]
    pub const fn none() -> Self {
        Self {
            logo_light: None,
            logo_dark: None,
            scale: None,
        }
    }

    /// The path of the logo of the light themes.
    pub(crate) fn logo_light_path(&self) -> Option<String> {
        self.logo_light.as_ref().map(BrandFile::path)
    }

    /// The path of the logo of the dark themes.
    pub(crate) fn logo_dark_path(&self) -> Option<String> {
        self.logo_dark.as_ref().map(BrandFile::path)
    }

    /// The nine colors of the brand scale, lightest first, each `#rrggbb` (DSG-2.5).
    pub(crate) fn scale(&self) -> Option<Vec<String>> {
        self.scale
            .map(|scale| scale.iter().map(ToString::to_string).collect())
    }

    /// The answer of `GET /brand/{identity}` for the file whose identity is exactly
    /// `identity`: its bytes, with its type, the policy of a file and a year of cache
    /// (CON-43.3); `None` when no file of the brand has that identity.
    pub(crate) fn file(&self, identity: &str) -> Option<Reply> {
        let found = [&self.logo_light, &self.logo_dark]
            .into_iter()
            .flatten()
            .find(|file| file.identity == identity)?;
        let file = StaticFile {
            media_type: found.media_type.to_owned(),
            policy: ContentPolicy::File,
            bytes: found.bytes.clone(),
            compressed: Vec::new(),
        };
        Some(Reply::new(Status::Ok, ReplyBody::File(file)).with_caching(Caching::Immutable))
    }
}
