//! Images (8.5, number 9): images and typefaces of the brand.
//!
//! The door of image decoding and writing again (CON-3.3): `image`, with only its PNG, JPEG
//! and WebP decoders and encoders; and of reading a company typeface (DSG-4.11): its WOFF2
//! container, its Brotli stream by `brotli-decompressor` and its tables by `read-fonts`
//! (technology 9.2, 9.3). No other module of Ceyx uses these libraries.
//!
//! - [`clean_logo`] checks the logo of the brand and writes it again without metadata
//!   (ADM-10.2);
//! - [`check_typeface_file`] checks one file of the company typeface and gives its
//!   `size-adjust` (ADM-10.5, DSG-4.11).

mod logo;
mod typeface;

pub use logo::{Logo, LogoFormat, clean_logo};
pub use typeface::{AcceptedTypefaceFile, SizeAdjust, check_typeface_file};

#[cfg(test)]
mod tests;
