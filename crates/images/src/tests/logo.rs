//! ADM-10.2: the logo is PNG or WebP, within its limits, decoded and written again without
//! metadata (administration test case 31).

use std::io::Cursor;

use ceyx_contracts::error::ErrorCode;
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};

use super::png_chunks::{chunk_types, with_chunk_after_header};
use crate::{LogoFormat, clean_logo};

fn encoded(width: u32, height: u32, format: ImageFormat) -> Vec<u8> {
    let image = RgbaImage::from_pixel(width, height, Rgba([12, 80, 160, 255]));
    let mut written = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image)
        .write_to(&mut written, format)
        .unwrap();
    written.into_inner()
}

fn assert_refused(file: &[u8]) {
    let failure = clean_logo(file).unwrap_err();
    assert_eq!(failure.code_text(), ErrorCode::ADM_BRAND_LOGO.as_str());
}

#[test]
fn adm_10_2_a_logo_in_svg_is_refused() {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100"><rect width="200" height="100"/></svg>"#;
    assert_refused(svg);
}

#[test]
fn adm_10_2_a_logo_of_2000_pixels_is_refused() {
    assert_refused(&encoded(2000, 100, ImageFormat::Png));
    assert_refused(&encoded(100, 2000, ImageFormat::Png));
}

#[test]
fn adm_10_2_a_png_with_location_metadata_is_stored_without_metadata() {
    let plain = encoded(400, 100, ImageFormat::Png);
    let with_location =
        with_chunk_after_header(&plain, *b"eXIf", b"MM\x00\x2aGPSLatitude 40.4168 N");
    let with_text = with_chunk_after_header(&with_location, *b"tEXt", b"Location\x00Madrid");
    assert!(chunk_types(&with_text).contains(&"eXIf".to_owned()));

    let logo = clean_logo(&with_text).unwrap();

    assert_eq!(logo.format(), LogoFormat::Png);
    assert_eq!((logo.width(), logo.height()), (400, 100));
    assert_eq!(chunk_types(logo.file()), ["IHDR", "IDAT", "IEND"]);
    let decoded = image::load_from_memory(logo.file()).unwrap().to_rgba8();
    assert_eq!(decoded.get_pixel(0, 0), &Rgba([12, 80, 160, 255]));
}

#[test]
fn adm_10_2_a_webp_logo_is_accepted_and_written_again_as_webp() {
    let logo = clean_logo(&encoded(160, 64, ImageFormat::WebP)).unwrap();

    assert_eq!(logo.format(), LogoFormat::Webp);
    assert_eq!(image::guess_format(logo.file()).unwrap(), ImageFormat::WebP);
    assert_eq!((logo.width(), logo.height()), (160, 64));
}

#[test]
fn adm_10_2_a_logo_in_another_format_is_refused() {
    assert_refused(&encoded(200, 100, ImageFormat::Jpeg));
    assert_refused(b"not an image at all");
}

#[test]
fn adm_10_2_the_limits_of_its_sides() {
    assert!(clean_logo(&encoded(1024, 1024, ImageFormat::Png)).is_ok());
    assert!(clean_logo(&encoded(64, 64, ImageFormat::Png)).is_ok());
    assert_refused(&encoded(1025, 100, ImageFormat::Png));
    assert_refused(&encoded(100, 1025, ImageFormat::Png));
    assert_refused(&encoded(400, 63, ImageFormat::Png));
}

#[test]
fn adm_10_2_a_logo_over_512_kib_is_refused() {
    let plain = encoded(400, 100, ImageFormat::Png);
    let room = 512 * 1024 - plain.len() - 12;
    let at_limit = with_chunk_after_header(&plain, *b"prVt", &vec![b'a'; room]);
    assert_eq!(at_limit.len(), 512 * 1024);
    assert!(clean_logo(&at_limit).is_ok());
    let over_limit = with_chunk_after_header(&plain, *b"prVt", &vec![b'a'; room + 1]);
    assert_refused(&over_limit);
}

#[test]
fn adm_10_2_a_damaged_png_is_refused() {
    let plain = encoded(400, 100, ImageFormat::Png);
    assert_refused(&plain[..plain.len() / 2]);
}

#[test]
fn adm_10_2_writing_again_is_deterministic() {
    let file = encoded(300, 80, ImageFormat::Png);
    assert_eq!(
        clean_logo(&file).unwrap().file(),
        clean_logo(&file).unwrap().file()
    );
}
