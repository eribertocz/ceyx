//! The browser application inside the executable (ADM-8.1, CIN-4.6): the files `build.rs`
//! embedded, made into the application the web door serves, the entry document revalidated at
//! every load and each hashed file cached for a year (ADM-8.7), each in Brotli, gzip or neither
//! by `Accept-Encoding` (ADM-8.12).

use ceyx_http_server::{ContentCoding, ContentPolicy, StaticFile};
use ceyx_web_door::Application;

/// The name of the entry document among the embedded files.
const ENTRY_DOCUMENT: &str = "index.html";

/// The start of the name of each hashed file served at `GET /assets/{file}`.
const ASSETS_PREFIX: &str = "assets/";

/// The media type of the entry document, also when the executable holds no application.
const ENTRY_MEDIA_TYPE: &str = "text/html; charset=utf-8";

/// A file of the browser application, embedded by `build.rs` with its compressed forms.
#[derive(Debug)]
pub(crate) struct EmbeddedFile {
    /// Its name in the built folder: `index.html` or `assets/<file>`.
    pub(crate) name: &'static str,
    /// Its media type.
    pub(crate) media_type: &'static str,
    /// Its bytes.
    pub(crate) bytes: &'static [u8],
    /// Its Brotli form.
    pub(crate) brotli: &'static [u8],
    /// Its gzip form.
    pub(crate) gzip: &'static [u8],
}

/// The table `build.rs` wrote.
mod embedded {
    use super::EmbeddedFile;

    include!(concat!(env!("OUT_DIR"), "/application_files.rs"));
}

/// The browser application inside the executable.
pub(crate) fn application() -> Application {
    application_of(embedded::APPLICATION_FILES)
}

/// The application of `files`: its entry document `index.html`, empty when there is none, and
/// each file of `assets/` by its name.
pub(crate) fn application_of(files: &[EmbeddedFile]) -> Application {
    let entry = files
        .iter()
        .find(|file| file.name == ENTRY_DOCUMENT)
        .map_or_else(empty_entry, static_file);
    let assets = files.iter().filter_map(|file| {
        file.name
            .strip_prefix(ASSETS_PREFIX)
            .map(|name| (name.to_owned(), static_file(file)))
    });
    Application::new(entry, assets)
}

/// The served form of `file`, with its Brotli and gzip forms.
fn static_file(file: &EmbeddedFile) -> StaticFile {
    StaticFile {
        media_type: file.media_type.to_owned(),
        policy: ContentPolicy::File,
        bytes: file.bytes.to_vec(),
        compressed: vec![
            (ContentCoding::Brotli, file.brotli.to_vec()),
            (ContentCoding::Gzip, file.gzip.to_vec()),
        ],
    }
}

/// The empty entry document of an executable without the browser application (CIN-4.6).
fn empty_entry() -> StaticFile {
    StaticFile {
        media_type: ENTRY_MEDIA_TYPE.to_owned(),
        policy: ContentPolicy::Application,
        bytes: Vec::new(),
        compressed: Vec::new(),
    }
}

/// The files of the browser application inside the executable as they are stored (STO-11.7,
/// ADM-8.12): each by its name, and its Brotli and gzip forms as `<name>.br` and `<name>.gz`.
pub(crate) fn stored_files() -> Vec<(String, Vec<u8>)> {
    stored_files_of(embedded::APPLICATION_FILES)
}

/// The files `files` as they are stored.
pub(crate) fn stored_files_of(files: &[EmbeddedFile]) -> Vec<(String, Vec<u8>)> {
    files
        .iter()
        .flat_map(|file| {
            [
                (file.name.to_owned(), file.bytes.to_vec()),
                (format!("{}.br", file.name), file.brotli.to_vec()),
                (format!("{}.gz", file.name), file.gzip.to_vec()),
            ]
        })
        .collect()
}
