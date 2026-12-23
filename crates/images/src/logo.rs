//! ADM-10.2: the logo of the brand, PNG or WebP within its limits, decoded and written again
//! without metadata (CON-3.3).

use std::io::Cursor;

use ceyx_contracts::error::{ErrorCode, Failure};
use image::{DynamicImage, ImageFormat, ImageReader, Limits};

/// The most bytes a logo file has: 512 KiB (ADM-10.2).
const MOST_FILE_BYTES: usize = 512 * 1024;

/// The most pixels of each side of a logo (ADM-10.2).
const MOST_SIDE_PIXELS: u32 = 1024;

/// The fewest pixels of the height of a logo (ADM-10.2).
const LEAST_HEIGHT_PIXELS: u32 = 64;

/// The format of a logo: PNG or WebP (ADM-10.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogoFormat {
    /// PNG.
    Png,
    /// WebP.
    Webp,
}

impl LogoFormat {
    /// The format of `file`, if it is one a logo may have.
    fn of(file: &[u8]) -> Option<Self> {
        match image::guess_format(file) {
            Ok(ImageFormat::Png) => Some(Self::Png),
            Ok(ImageFormat::WebP) => Some(Self::Webp),
            _ => None,
        }
    }

    /// The format of the library.
    const fn image_format(self) -> ImageFormat {
        match self {
            Self::Png => ImageFormat::Png,
            Self::Webp => ImageFormat::WebP,
        }
    }
}

/// A logo that passed ADM-10.2, written again without metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Logo {
    format: LogoFormat,
    width: u32,
    height: u32,
    file: Vec<u8>,
}

impl Logo {
    /// Its format, the one of the file given.
    ///
    /// ```
    /// use ceyx_images::{LogoFormat, clean_logo};
    ///
    /// # let mut png = std::io::Cursor::new(Vec::new());
    /// # let drawn = image::DynamicImage::new_rgb8(128, 64);
    /// # drawn.write_to(&mut png, image::ImageFormat::Png).unwrap();
    /// # let png = png.into_inner();
    /// // `png` is a PNG file of 128 by 64 pixels.
    /// let logo = clean_logo(&png).unwrap();
    /// assert_eq!(logo.format(), LogoFormat::Png);
    /// ```
    #[must_use]
    pub const fn format(&self) -> LogoFormat {
        self.format
    }

    /// Its width in pixels.
    ///
    /// ```
    /// use ceyx_images::clean_logo;
    ///
    /// # let mut png = std::io::Cursor::new(Vec::new());
    /// # let drawn = image::DynamicImage::new_rgb8(128, 64);
    /// # drawn.write_to(&mut png, image::ImageFormat::Png).unwrap();
    /// # let png = png.into_inner();
    /// // `png` is a PNG file of 128 by 64 pixels.
    /// let logo = clean_logo(&png).unwrap();
    /// assert_eq!(logo.width(), 128);
    /// ```
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Its height in pixels.
    ///
    /// ```
    /// use ceyx_images::clean_logo;
    ///
    /// # let mut png = std::io::Cursor::new(Vec::new());
    /// # let drawn = image::DynamicImage::new_rgb8(128, 64);
    /// # drawn.write_to(&mut png, image::ImageFormat::Png).unwrap();
    /// # let png = png.into_inner();
    /// // `png` is a PNG file of 128 by 64 pixels.
    /// let logo = clean_logo(&png).unwrap();
    /// assert_eq!(logo.height(), 64);
    /// ```
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// The file written again in its format: only its pixels, without metadata.
    ///
    /// ```
    /// use ceyx_images::clean_logo;
    ///
    /// # let mut png = std::io::Cursor::new(Vec::new());
    /// # let drawn = image::DynamicImage::new_rgb8(128, 64);
    /// # drawn.write_to(&mut png, image::ImageFormat::Png).unwrap();
    /// # let png = png.into_inner();
    /// // `png` is a PNG file of 128 by 64 pixels.
    /// let logo = clean_logo(&png).unwrap();
    /// // A logo already without metadata is written again as the same file.
    /// assert_eq!(clean_logo(logo.file()).unwrap(), logo);
    /// ```
    #[must_use]
    pub fn file(&self) -> &[u8] {
        &self.file
    }
}

/// Checks the logo `file` and writes it again without metadata (ADM-10.2): a PNG or a WebP
/// of at most 512 KiB and 1 024 × 1 024 pixels, and at least 64 pixels high. It is decoded
/// and encoded again in its own format, so nothing but its pixels is kept.
///
/// ```
/// use ceyx_images::clean_logo;
///
/// # let mut png = std::io::Cursor::new(Vec::new());
/// # let drawn = image::DynamicImage::new_rgb8(128, 64);
/// # drawn.write_to(&mut png, image::ImageFormat::Png).unwrap();
/// # let png = png.into_inner();
/// // `png` is a PNG file of 128 by 64 pixels.
/// let logo = clean_logo(&png).unwrap();
/// assert_eq!((logo.width(), logo.height()), (128, 64));
/// let refusal = clean_logo(b"<svg/>").unwrap_err();
/// assert_eq!(refusal.code_text(), "CYX_ADM_BRAND_LOGO");
/// ```
///
/// # Errors
///
/// `CYX_ADM_BRAND_LOGO` when the file is not PNG or WebP (SVG among them), is larger than
/// its limits, cannot be decoded, or is less than 64 pixels high.
pub fn clean_logo(file: &[u8]) -> Result<Logo, Failure> {
    if file.len() > MOST_FILE_BYTES {
        return Err(refused());
    }
    let format = LogoFormat::of(file).ok_or_else(refused)?;
    let image = decode(file, format.image_format()).ok_or_else(refused)?;
    let (width, height) = (image.width(), image.height());
    if height < LEAST_HEIGHT_PIXELS {
        return Err(refused());
    }
    let mut written = Cursor::new(Vec::new());
    image
        .write_to(&mut written, format.image_format())
        .map_err(|_| Failure::internal())?;
    Ok(Logo {
        format,
        width,
        height,
        file: written.into_inner(),
    })
}

/// The image of `file`, decoded only within the limits of its sides.
fn decode(file: &[u8], format: ImageFormat) -> Option<DynamicImage> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MOST_SIDE_PIXELS);
    limits.max_image_height = Some(MOST_SIDE_PIXELS);
    let mut reader = ImageReader::with_format(Cursor::new(file), format);
    reader.limits(limits);
    reader.decode().ok()
}

/// The failure of a logo outside ADM-10.2.
fn refused() -> Failure {
    Failure::new(ErrorCode::ADM_BRAND_LOGO)
}
