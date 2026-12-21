//! CON-3.13: an image of a dashboard, PNG, JPEG or WebP within the limits of CON-2.24,
//! decoded and written again without metadata (EXP-7.4).

use std::io::Cursor;

use image::{DynamicImage, ImageFormat, Rgb, RgbImage};

use super::png_chunks::{chunk_types, with_chunk_after_header};
use crate::{ImageMediaType, clean_dashboard_image};

/// An image of `width` × `height` pixels of one color, encoded in `format`.
fn encoded(width: u32, height: u32, format: ImageFormat) -> Vec<u8> {
    let image = RgbImage::from_pixel(width, height, Rgb([12, 80, 160]));
    let mut written = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(image)
        .write_to(&mut written, format)
        .unwrap();
    written.into_inner()
}

#[test]
fn con_3_13_each_format_is_written_again_in_itself_without_metadata() {
    let with_text = with_chunk_after_header(
        &encoded(40, 20, ImageFormat::Png),
        *b"tEXt",
        b"Location\x00Madrid",
    );
    let png = clean_dashboard_image(&with_text).unwrap();
    assert_eq!(
        (png.media_type, png.width, png.height),
        (ImageMediaType::Png, 40, 20)
    );
    assert_eq!(chunk_types(&png.file), ["IHDR", "IDAT", "IEND"]);
    let jpeg = clean_dashboard_image(&encoded(16, 8, ImageFormat::Jpeg)).unwrap();
    assert_eq!(jpeg.media_type.as_str(), "image/jpeg");
    let webp = clean_dashboard_image(&encoded(16, 8, ImageFormat::WebP)).unwrap();
    assert_eq!(webp.media_type.as_str(), "image/webp");
    assert_eq!(ImageMediaType::Png.as_str(), "image/png");
}

#[test]
fn con_3_13_an_svg_or_a_broken_file_is_not_an_image() {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg"/>"#;
    assert_eq!(
        clean_dashboard_image(svg).unwrap_err().code_text(),
        "CYX_CON_IMAGE_FORMAT"
    );
    let mut broken = encoded(40, 20, ImageFormat::Png);
    broken.truncate(40);
    assert_eq!(
        clean_dashboard_image(&broken).unwrap_err().code_text(),
        "CYX_CON_IMAGE_FORMAT"
    );
}

#[test]
fn con_2_24_an_image_over_its_bytes_or_its_pixels_is_too_large() {
    let wide = encoded(4_097, 1, ImageFormat::Png);
    assert_eq!(
        clean_dashboard_image(&wide).unwrap_err().code_text(),
        "CYX_CON_IMAGE_TOO_LARGE"
    );
    let heavy = vec![0_u8; 2_000_001];
    assert_eq!(
        clean_dashboard_image(&heavy).unwrap_err().code_text(),
        "CYX_CON_IMAGE_TOO_LARGE"
    );
    assert!(clean_dashboard_image(&encoded(4_096, 1, ImageFormat::Png)).is_ok());
}
