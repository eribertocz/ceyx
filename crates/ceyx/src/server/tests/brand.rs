//! The brand the door serves, read at start (ADM-10.1): each logo read again and written again
//! by Images; a logo that can no longer be read fails with `CYX_ADM_BRAND_LOGO`.

use std::path::Path;
use std::sync::Arc;

use ceyx_clock_and_randomness::{ManualClock, Randomness, WallTime};
use ceyx_crypto::SystemRandomness;

use super::{built, configuration_text, folder, free_port, provider};
use crate::server::door::web_door;

/// The side of the logo, in pixels: the least height ADM-10.2 accepts.
const LOGO_SIDE: u32 = 64;

/// The CRC-32 of PNG (ISO 3309) of `bytes`.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// The Adler-32 of zlib of `bytes`.
fn adler32(bytes: &[u8]) -> u32 {
    let (mut low, mut high) = (1_u32, 0_u32);
    for byte in bytes {
        low = (low + u32::from(*byte)) % 65_521;
        high = (high + low) % 65_521;
    }
    (high << 16) | low
}

/// The PNG chunk `chunk_type` of `data`.
fn chunk(chunk_type: [u8; 4], data: &[u8]) -> Vec<u8> {
    let mut typed = chunk_type.to_vec();
    typed.extend_from_slice(data);
    let mut chunk = u32::try_from(data.len()).unwrap().to_be_bytes().to_vec();
    chunk.extend_from_slice(&typed);
    chunk.extend_from_slice(&crc32(&typed).to_be_bytes());
    chunk
}

/// An invented grey PNG of 64 × 64 pixels, its pixels in one stored deflate block.
fn logo_png() -> Vec<u8> {
    let row_bytes = usize::try_from(LOGO_SIDE).unwrap();
    let mut pixels = Vec::new();
    for _ in 0..LOGO_SIDE {
        pixels.push(0);
        pixels.extend(std::iter::repeat_n(128, row_bytes));
    }
    let length = u16::try_from(pixels.len()).unwrap();
    let mut compressed = vec![0x78, 0x01, 0x01];
    compressed.extend_from_slice(&length.to_le_bytes());
    compressed.extend_from_slice(&(!length).to_le_bytes());
    compressed.extend_from_slice(&pixels);
    compressed.extend_from_slice(&adler32(&pixels).to_be_bytes());
    let mut header = LOGO_SIDE.to_be_bytes().to_vec();
    header.extend_from_slice(&LOGO_SIDE.to_be_bytes());
    header.extend_from_slice(&[8, 0, 0, 0, 0]);
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend(chunk(*b"IHDR", &header));
    png.extend(chunk(*b"IDAT", &compressed));
    png.extend(chunk(*b"IEND", &[]));
    png
}

/// Whether the door of a server whose brand names the logo `logo` for both themes builds, or
/// the debug text of its failure.
fn door_with_logo(name: &str, logo: &Path) -> Result<(), String> {
    let folder = folder(name);
    let path = logo.display().to_string().replace('\\', "/");
    let text = configuration_text(&folder, free_port())
        + &format!("\n[brand]\nlogo_light = '{path}'\nlogo_dark = '{path}'\n");
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
        1_796_893_200_000_000_000,
    )));
    let randomness: &'static dyn Randomness = Box::leak(Box::new(SystemRandomness));
    let (shared, configuration) = built(&folder, &text, &clock, randomness, provider());
    web_door(shared, &configuration)
        .map(|_| ())
        .map_err(|failure| format!("{failure:?}"))
}

#[test]
fn adm_10_1_the_door_serves_the_logos_of_the_brand_read_at_start() {
    let folder = folder("brand-logo-files");
    let logo = folder.join("logo.png");
    std::fs::write(&logo, logo_png()).unwrap();
    assert_eq!(door_with_logo("brand-logo", &logo), Ok(()));
}

#[test]
fn adm_10_1_a_logo_that_can_no_longer_be_read_fails_with_adm_brand_logo() {
    let folder = folder("brand-logo-gone-files");
    let logo = folder.join("gone.png");
    let failure = door_with_logo("brand-logo-gone", &logo).unwrap_err();
    assert!(failure.contains("ADM_BRAND_LOGO"), "{failure}");
}
