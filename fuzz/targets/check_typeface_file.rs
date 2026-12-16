//! `check_typeface_file` of Images: the WOFF2 reader of a company typeface (ADM-10.5).
#![no_main]

use ceyx_images::check_typeface_file;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    let _ = check_typeface_file(input);
});
