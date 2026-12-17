//! `clean_logo` of Images: the PNG, JPEG and WebP readers of a logo (CON-3.3).
#![no_main]

use ceyx_images::clean_logo;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    let _ = clean_logo(input);
});
