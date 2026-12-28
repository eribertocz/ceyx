//! The browser application inside the executable (ADM-8.1, CIN-4.6): what `build.rs` embeds of
//! the built folder and in which order (ENG-4.1), and how the door serves it: the entry document
//! revalidated, each hashed file cached for a year (test case 35, ADM-8.7), each in Brotli, gzip
//! or neither by `Accept-Encoding` (test case 29, ADM-8.12). The files are invented (TST-1.5).

use std::path::{Path, PathBuf};

use ceyx_configuration::{Registry, read};
use ceyx_http_server::{AcceptedCodings, ContentCoding, Handler, InboundRequest};
use ceyx_web_door::{Brand, InstallationValues, WebDoor};

use super::door::get;
use super::{configuration_text, folder, free_port};
use crate::server::application::{EmbeddedFile, application_of, stored_files_of};
use crate::server::embedding::{EMPTY_TABLE, Listed, listed, table};

/// The invented entry document.
const ENTRY: &[u8] =
    b"<!doctype html><script type=\"module\" src=\"/assets/index-AAAA.js\"></script>";

/// The invented script.
const SCRIPT: &[u8] = b"export const invented = 1;";

/// The invented files of a built application: the entry document and one hashed script.
const FILES: [EmbeddedFile; 2] = [
    EmbeddedFile {
        name: "index.html",
        media_type: "text/html; charset=utf-8",
        bytes: ENTRY,
        brotli: b"entry in brotli",
        gzip: b"entry in gzip",
    },
    EmbeddedFile {
        name: "assets/index-AAAA.js",
        media_type: "text/javascript; charset=utf-8",
        bytes: SCRIPT,
        brotli: b"script in brotli",
        gzip: b"script in gzip",
    },
];

/// Writes `names` in `folder`, each with its own name as its bytes.
fn write(folder: &Path, names: &[&str]) {
    for name in names {
        let path = folder.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, name.as_bytes()).unwrap();
    }
}

/// Each of `names` with its Brotli and gzip forms.
fn with_forms(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .flat_map(|name| {
            [
                (*name).to_owned(),
                format!("{name}.br"),
                format!("{name}.gz"),
            ]
        })
        .collect()
}

/// A folder `name` of the tests holding `names`.
fn built_folder(name: &str, names: &[String]) -> PathBuf {
    let folder = folder(name).join("browser");
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    write(&folder, &names);
    folder
}

/// The door of an invented installation serving the application of `files`.
fn door_of(name: &str, files: &[EmbeddedFile]) -> WebDoor {
    let text = configuration_text(&folder(name), free_port());
    let configuration = read(&text, &Registry::installation_0_4_0()).unwrap();
    let installation = InstallationValues::read(&configuration).unwrap();
    WebDoor::new(
        application_of(files),
        Brand::new(None, None, None),
        &installation,
    )
}

/// The answer of `door` to `request`, written out.
fn answer(door: &WebDoor, request: InboundRequest) -> String {
    let reply = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(door.handle(request));
    format!("{reply:?}")
}

/// `bytes` as the written-out answer lists them.
fn listed_bytes(bytes: &[u8]) -> String {
    format!("{bytes:?}")
}

#[test]
fn adm_8_1_cin_4_6_the_built_folder_is_listed_entry_first_then_each_asset_by_name() {
    let folder = built_folder(
        "embedding-listed",
        &with_forms(&[
            "assets/index-B.css",
            "assets/index-A.js",
            "assets/inter-400.woff2",
            "assets/inter-400.woff",
            "index.html",
            "manifest.json",
        ]),
    );
    let files = listed(&folder).unwrap();
    let names: Vec<(&str, &str)> = files
        .iter()
        .map(|file| (file.name.as_str(), file.media_type))
        .collect();
    assert_eq!(
        names,
        [
            ("index.html", "text/html; charset=utf-8"),
            ("assets/index-A.js", "text/javascript; charset=utf-8"),
            ("assets/index-B.css", "text/css; charset=utf-8"),
            ("assets/inter-400.woff", "font/woff"),
            ("assets/inter-400.woff2", "font/woff2"),
        ]
    );
    assert_eq!(files[1].path, folder.join("assets").join("index-A.js"));
}

#[test]
fn idy_1_6_the_test_case_10_the_manifest_and_the_icons_are_embedded_with_their_types() {
    let folder = built_folder(
        "embedding-installed",
        &with_forms(&[
            "assets/ceyx-A.webmanifest",
            "assets/icon-A.png",
            "index.html",
        ]),
    );
    let files = listed(&folder).unwrap();
    let types: Vec<&str> = files.iter().map(|file| file.media_type).collect();
    assert_eq!(
        types,
        [
            "text/html; charset=utf-8",
            "application/manifest+json",
            "image/png"
        ]
    );
}

#[test]
fn cin_4_6_a_folder_that_is_not_a_built_application_fails_the_build() {
    let cases: [(&str, Vec<String>); 6] = [
        ("embedding-no-entry", with_forms(&["assets/index-A.js"])),
        (
            "embedding-no-brotli",
            vec!["index.html".to_owned(), "index.html.gz".to_owned()],
        ),
        (
            "embedding-no-gzip",
            [
                with_forms(&["index.html"]),
                vec![
                    "assets/index-A.js".to_owned(),
                    "assets/index-A.js.br".to_owned(),
                ],
            ]
            .concat(),
        ),
        (
            "embedding-unknown-kind",
            with_forms(&["index.html", "assets/data.bin"]),
        ),
        (
            "embedding-other-file",
            with_forms(&["index.html", "robots.txt"]),
        ),
        (
            "embedding-nested",
            with_forms(&["index.html", "assets/fonts/inter.woff2"]),
        ),
    ];
    for (name, names) in cases {
        let folder = built_folder(name, &names);
        assert!(listed(&folder).is_err(), "{name}");
    }
    assert!(listed(Path::new("/nonexistent/ceyx/application")).is_err());
}

#[test]
fn cin_4_6_eng_4_1_the_same_folder_gives_the_same_table_in_a_fixed_order() {
    let names = with_forms(&["assets/index-B.css", "assets/index-A.js", "index.html"]);
    let first = table(&listed(&built_folder("embedding-same-1", &names)).unwrap()).unwrap();
    let again = table(&listed(&built_folder("embedding-same-1", &names)).unwrap()).unwrap();
    assert_eq!(first, again);
    let entry = first.find("\"index.html\"").unwrap();
    let script = first.find("\"assets/index-A.js\"").unwrap();
    let sheet = first.find("\"assets/index-B.css\"").unwrap();
    assert!(entry < script && script < sheet, "{first}");
    let file = Listed {
        name: "index.html".to_owned(),
        media_type: "text/html; charset=utf-8",
        path: PathBuf::from("/built/index.html"),
    };
    assert_eq!(
        table(&[file]).unwrap(),
        "/// The files of the browser application inside the executable (CIN-4.6).\n\
         pub(crate) const APPLICATION_FILES: &[EmbeddedFile] = &[\n    \
         EmbeddedFile { name: \"index.html\", media_type: \"text/html; charset=utf-8\", \
         bytes: include_bytes!(\"/built/index.html\"), \
         brotli: include_bytes!(\"/built/index.html.br\"), \
         gzip: include_bytes!(\"/built/index.html.gz\") },\n];\n"
    );
}

#[test]
fn cin_4_6_without_the_application_the_entry_document_is_empty() {
    assert!(EMPTY_TABLE.contains("&[EmbeddedFile] = &[];"));
    let door = door_of("application-none", &[]);
    let entry = answer(&door, get("/", &[]));
    assert!(entry.contains("bytes: [], compressed: []"), "{entry}");
    assert!(entry.contains("caching: Revalidate"), "{entry}");
    let script = answer(&door, get("/assets/index-AAAA.js", &[]));
    assert!(!script.contains(&listed_bytes(SCRIPT)), "{script}");
}

#[test]
fn adm_8_7_test_case_35_a_hashed_static_file_and_the_entry_document() {
    let door = door_of("application-caching", &FILES);
    let script = answer(&door, get("/assets/index-AAAA.js", &[]));
    assert!(script.contains("caching: Immutable"), "{script}");
    assert!(script.contains(&listed_bytes(SCRIPT)), "{script}");
    assert!(script.contains("policy: File"), "{script}");
    for path in ["/", "/home"] {
        let entry = answer(&door, get(path, &[]));
        assert!(entry.contains("caching: Revalidate"), "{entry}");
        assert!(entry.contains(&listed_bytes(ENTRY)), "{entry}");
        assert!(entry.contains("policy: Application"), "{entry}");
    }
}

#[test]
fn adm_8_12_test_case_29_a_static_file_in_brotli_gzip_or_neither_by_accept_encoding() {
    let door = door_of("application-codings", &FILES);
    for (path, file) in [("/assets/index-AAAA.js", &FILES[1]), ("/", &FILES[0])] {
        let written = answer(&door, get(path, &[]));
        let forms = format!(
            "compressed: [(Brotli, {}), (Gzip, {})]",
            listed_bytes(file.brotli),
            listed_bytes(file.gzip)
        );
        assert!(written.contains(&forms), "{written}");
    }
    let available = [ContentCoding::Brotli, ContentCoding::Gzip];
    for (accepted, chosen) in [
        (Some("br, gzip"), Some(ContentCoding::Brotli)),
        (Some("gzip"), Some(ContentCoding::Gzip)),
        (Some("identity"), None),
        (None, None),
    ] {
        let headers: Vec<(&str, &str)> = accepted
            .map(|value| ("Accept-Encoding", value))
            .into_iter()
            .collect();
        let request = get("/assets/index-AAAA.js", &headers);
        assert_eq!(
            AcceptedCodings::of(&request.head).choose(&available),
            chosen,
            "{accepted:?}"
        );
    }
}

#[test]
fn adm_8_10_the_entry_document_has_no_inline_script_or_style() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../browser/index.html");
    let document = std::fs::read_to_string(path).unwrap();
    assert_eq!(
        document.lines().next(),
        Some("<!doctype html>"),
        "{document}"
    );
    assert!(
        document.contains("<meta charset=\"utf-8\" />"),
        "{document}"
    );
    assert!(
        document
            .contains("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />"),
        "{document}"
    );
    assert_eq!(document.matches("<script").count(), 1, "{document}");
    assert!(
        document.contains("<script type=\"module\" src=\"/src/main.ts\"></script>"),
        "{document}"
    );
    assert!(!document.contains("<style"), "{document}");
    assert!(!document.contains("style="), "{document}");
}

#[test]
fn sto_11_7_each_file_is_stored_whole_with_its_brotli_and_gzip_forms_beside_it() {
    let stored = stored_files_of(&FILES);
    let names: Vec<&str> = stored.iter().map(|(name, _)| name.as_str()).collect();
    let expected: Vec<String> = FILES
        .iter()
        .flat_map(|file| ["", ".br", ".gz"].map(|end| format!("{}{end}", file.name)))
        .collect();
    assert_eq!(names, expected);
    assert_eq!(stored[0].1, FILES[0].bytes);
    assert_eq!(stored[1].1, FILES[0].brotli);
    assert_eq!(stored[2].1, FILES[0].gzip);
}
