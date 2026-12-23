//! CON-3.13: an image of a dashboard, PNG, JPEG or WebP recognized by its content, decoded
//! within the limits of CON-2.24 and written again without metadata, animation or color
//! profile.

use std::io::Cursor;

use ceyx_contracts::error::{ErrorCode, Failure};
use image::error::ImageError;
use image::{DynamicImage, ImageFormat, ImageReader, Limits};

/// The most bytes of one image of a dashboard: 2 MB (CON-2.24).
const MOST_FILE_BYTES: usize = 2_000_000;

/// The most pixels of each side of an image of a dashboard (CON-2.24).
const MOST_SIDE_PIXELS: u32 = 4_096;

/// The media type of an image of a dashboard (CON-2.11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageMediaType {
    /// `image/png`.
    Png,
    /// `image/jpeg`.
    Jpeg,
    /// `image/webp`.
    Webp,
}

impl ImageMediaType {
    /// The media type of `file`, recognized by its content, if it is one an image may have.
    fn of(file: &[u8]) -> Option<Self> {
        match image::guess_format(file) {
            Ok(ImageFormat::Png) => Some(Self::Png),
            Ok(ImageFormat::Jpeg) => Some(Self::Jpeg),
            Ok(ImageFormat::WebP) => Some(Self::Webp),
            _ => None,
        }
    }

    /// The format of the library.
    const fn image_format(self) -> ImageFormat {
        match self {
            Self::Png => ImageFormat::Png,
            Self::Jpeg => ImageFormat::Jpeg,
            Self::Webp => ImageFormat::WebP,
        }
    }

    /// The media type as CON-2.11 writes it.
    ///
    /// ```
    /// use ceyx_images::ImageMediaType;
    ///
    /// assert_eq!(ImageMediaType::Webp.as_str(), "image/webp");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
        }
    }
}

/// An image of a dashboard that passed CON-3.13, written again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DashboardImage {
    /// Its media type, the one of the file given.
    pub media_type: ImageMediaType,
    /// Its width in pixels.
    pub width: u32,
    /// Its height in pixels.
    pub height: u32,
    /// The file written again in its format: only its pixels.
    pub file: Vec<u8>,
}

/// Checks the image `file` of a dashboard and writes it again (CON-3.13): a PNG, JPEG or WebP
/// recognized by its content, of at most 2 MB and 4 096 × 4 096 pixels (CON-2.24), decoded
/// and encoded again in its own format, so that nothing but its pixels is kept.
///
/// ```
/// use ceyx_images::{ImageMediaType, clean_dashboard_image};
///
/// # let mut png = std::io::Cursor::new(Vec::new());
/// # let drawn = image::DynamicImage::new_rgb8(3, 2);
/// # drawn.write_to(&mut png, image::ImageFormat::Png).unwrap();
/// # let png = png.into_inner();
/// // `png` is a PNG file of 3 by 2 pixels.
/// let cleaned = clean_dashboard_image(&png).unwrap();
/// assert_eq!(cleaned.media_type, ImageMediaType::Png);
/// assert_eq!((cleaned.width, cleaned.height), (3, 2));
/// let refusal = clean_dashboard_image(b"<svg/>").unwrap_err();
/// assert_eq!(refusal.code_text(), "CYX_CON_IMAGE_FORMAT");
/// ```
///
/// # Errors
///
/// `CYX_CON_IMAGE_TOO_LARGE` over a limit of CON-2.24, before it is decoded further;
/// `CYX_CON_IMAGE_FORMAT` when it is not PNG, JPEG or WebP (SVG among them) or cannot be
/// decoded.
pub fn clean_dashboard_image(file: &[u8]) -> Result<DashboardImage, Failure> {
    if file.len() > MOST_FILE_BYTES {
        return Err(Failure::new(ErrorCode::CON_IMAGE_TOO_LARGE));
    }
    let media_type =
        ImageMediaType::of(file).ok_or_else(|| Failure::new(ErrorCode::CON_IMAGE_FORMAT))?;
    let image = decode(file, media_type.image_format())?;
    let (width, height) = (image.width(), image.height());
    let mut written = Cursor::new(Vec::new());
    image
        .write_to(&mut written, media_type.image_format())
        .map_err(|_| Failure::internal())?;
    Ok(DashboardImage {
        media_type,
        width,
        height,
        file: written.into_inner(),
    })
}

/// The image of `file`, decoded only within the limits of its sides.
fn decode(file: &[u8], format: ImageFormat) -> Result<DynamicImage, Failure> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MOST_SIDE_PIXELS);
    limits.max_image_height = Some(MOST_SIDE_PIXELS);
    let mut reader = ImageReader::with_format(Cursor::new(file), format);
    reader.limits(limits);
    reader.decode().map_err(|error| match error {
        ImageError::Limits(_) => Failure::new(ErrorCode::CON_IMAGE_TOO_LARGE),
        _ => Failure::new(ErrorCode::CON_IMAGE_FORMAT),
    })
}
