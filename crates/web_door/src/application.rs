//! The browser application as it was built (CON-27.3, ADM-8.7): its entry document, the same
//! for every screen path, and its static files, each with its hash in its name; and the hashed
//! files of every other version stored (ADM-11.1, STO-11.7).
//!
//! A file of `GET /assets/{file}` the server does not build itself is looked up in the
//! `ceyx.bundle_files` of every version of the last step of `bundles`, which
//! [`Application::refresh`] reads from storage when the server starts and again when a round
//! of the feeds shows a new step of `bundles`. Found, it is read from storage once, kept in
//! memory while its version is in `bundles`, and served with the headers of ADM-8.7, with the
//! Brotli and gzip forms stored beside it as `<path>.br` and `<path>.gz` (ADM-8.12). The entry
//! document is always the one of the server's own version.

use std::collections::BTreeMap;
use std::sync::{Arc, PoisonError, RwLock};

use ceyx_contracts::error::Failure;
use ceyx_http_server::{
    Caching, ContentCoding, ContentPolicy, Reply, ReplyBody, StaticFile, Status,
};
use ceyx_storage::bundle::{StoredFile, read_bundles, read_file, read_files};
use ceyx_storage::store::ObjectStore;

/// The start of the path of each hashed file, as `ceyx.bundle_files` names it (ADM-8.7).
const ASSETS_PREFIX: &str = "assets/";

/// The end of the path of the Brotli form of a file (ADM-8.12).
const BROTLI_SUFFIX: &str = ".br";

/// The end of the path of the gzip form of a file (ADM-8.12).
const GZIP_SUFFIX: &str = ".gz";

/// The media type of a file of the application, by the end of its name; any other end is
/// served as bytes.
const MEDIA_TYPES: [(&str, &str); 8] = [
    (".html", "text/html; charset=utf-8"),
    (".js", "text/javascript; charset=utf-8"),
    (".css", "text/css; charset=utf-8"),
    (".woff2", "font/woff2"),
    (".woff", "font/woff"),
    (".svg", "image/svg+xml"),
    (".png", "image/png"),
    (".webmanifest", "application/manifest+json"),
];

/// The media type of a file whose end names no other.
const BYTES_MEDIA_TYPE: &str = "application/octet-stream";

/// A hashed file of another version, by its `{file}`: where its forms are stored and, once read,
/// its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
struct OtherFile {
    /// The file and its Brotli and gzip forms, when stored.
    stored: (StoredFile, Option<StoredFile>, Option<StoredFile>),
    /// The file as served, once read.
    read: Option<StaticFile>,
}

/// The hashed files of the other versions stored, held while their version is in `bundles`.
#[derive(Debug, Default)]
struct OtherFiles(RwLock<BTreeMap<String, OtherFile>>);

/// The files of the browser application inside the executable (ADM-8.1), and those of the
/// other versions stored (ADM-11.1).
#[derive(Clone, Debug)]
pub struct Application {
    /// The entry document.
    entry_document: StaticFile,
    /// The static files by their name, the `{file}` of `GET /assets/{file}`.
    assets: BTreeMap<String, StaticFile>,
    /// The hashed files of the other versions, shared by every clone.
    others: Arc<OtherFiles>,
}

impl PartialEq for Application {
    fn eq(&self, other: &Self) -> bool {
        self.entry_document == other.entry_document && self.assets == other.assets
    }
}

impl Eq for Application {}

impl Application {
    /// The application of `entry_document` and `assets`, each a name with its hash and its
    /// file. The entry document takes the policy of the application and every other file the
    /// policy of a file (ADM-8.9), whatever policy they come with.
    #[must_use]
    pub fn new(
        entry_document: StaticFile,
        assets: impl IntoIterator<Item = (String, StaticFile)>,
    ) -> Self {
        let with_policy = |file: StaticFile, policy| StaticFile { policy, ..file };
        Self {
            entry_document: with_policy(entry_document, ContentPolicy::Application),
            assets: assets
                .into_iter()
                .map(|(name, file)| (name, with_policy(file, ContentPolicy::File)))
                .collect(),
            others: Arc::new(OtherFiles::default()),
        }
    }

    /// The answer of a screen path: the entry document, revalidated at every load (ADM-8.7).
    pub(crate) fn entry(&self) -> Reply {
        Reply::new(Status::Ok, ReplyBody::File(self.entry_document.clone()))
            .with_caching(Caching::Revalidate)
    }

    /// The answer of `GET /assets/{file}` for the file named `name` of this version, cached
    /// for a year (ADM-8.7); `None` when the application has no such file.
    pub(crate) fn asset(&self, name: &str) -> Option<Reply> {
        let file = self.assets.get(name)?.clone();
        Some(served(file))
    }

    /// The answer of `GET /assets/{file}` for the file named `name` of another version stored,
    /// read from `store` the first time it is asked (ADM-11.1); `None` when no version stored
    /// has it.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when a stored form is absent or damaged: it is never served; the
    /// failure of the store.
    pub(crate) async fn other_asset(
        &self,
        store: &dyn ObjectStore,
        name: &str,
    ) -> Result<Option<Reply>, Failure> {
        let held = self
            .others
            .0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(name)
            .cloned();
        let Some(other) = held else {
            return Ok(None);
        };
        if let Some(file) = other.read {
            return Ok(Some(served(file)));
        }
        let (file, brotli, gzip) = &other.stored;
        let mut compressed = Vec::new();
        for (coding, form) in [(ContentCoding::Brotli, brotli), (ContentCoding::Gzip, gzip)] {
            if let Some(form) = form {
                compressed.push((coding, read_file(store, form).await?));
            }
        }
        let read = StaticFile {
            media_type: media_type_of(&file.path).to_owned(),
            policy: ContentPolicy::File,
            bytes: read_file(store, file).await?,
            compressed,
        };
        if let Some(entry) = self
            .others
            .0
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .get_mut(name)
        {
            entry.read = Some(read.clone());
        }
        Ok(Some(served(read)))
    }

    /// Reads `bundles` from `store` again and holds the hashed files of every version it
    /// lists, those already read kept, those of a version no longer listed dropped (ADM-11.1).
    /// A file of this version is served from the executable and is not held.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when `bundles` or a `ceyx.bundle_files` is damaged; the failure of
    /// the store. What was held stays held.
    pub async fn refresh(&self, store: &dyn ObjectStore) -> Result<(), Failure> {
        let mut listed: BTreeMap<String, StoredFile> = BTreeMap::new();
        for stored in read_bundles(store).await?.versions() {
            for file in read_files(store, &stored.version, &stored.files).await? {
                listed.insert(file.path.clone(), file);
            }
        }
        let mut found = BTreeMap::new();
        for (path, file) in &listed {
            let Some(name) = path.strip_prefix(ASSETS_PREFIX) else {
                continue;
            };
            let is_form = path.ends_with(BROTLI_SUFFIX) || path.ends_with(GZIP_SUFFIX);
            if is_form || self.assets.contains_key(name) {
                continue;
            }
            let form = |suffix: &str| listed.get(&format!("{path}{suffix}")).cloned();
            let stored = (file.clone(), form(BROTLI_SUFFIX), form(GZIP_SUFFIX));
            found.insert(name.to_owned(), stored);
        }
        let mut others = self
            .others
            .0
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        let kept: BTreeMap<String, OtherFile> = found
            .into_iter()
            .map(|(name, stored)| {
                let read = others
                    .get(&name)
                    .filter(|held| held.stored == stored)
                    .and_then(|held| held.read.clone());
                (name, OtherFile { stored, read })
            })
            .collect();
        *others = kept;
        Ok(())
    }
}

/// The answer 200 of `file`, cached for a year (ADM-8.7).
fn served(file: StaticFile) -> Reply {
    Reply::new(Status::Ok, ReplyBody::File(file)).with_caching(Caching::Immutable)
}

/// The media type of the file of `path`, by the end of its name.
fn media_type_of(path: &str) -> &'static str {
    MEDIA_TYPES
        .iter()
        .find(|(end, _)| path.ends_with(end))
        .map_or(BYTES_MEDIA_TYPE, |(_, media_type)| media_type)
}

#[cfg(test)]
mod tests {
    use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
    use ceyx_contracts::error::Failure;
    use ceyx_contracts::generated::Uuid;
    use ceyx_http_server::{ContentPolicy, StaticFile};
    use ceyx_storage::bundle::{parse_version, store_application, write_bundles};
    use ceyx_storage::removal::CondemnedContent;
    use ceyx_storage::sequence::{ContentName, StepWriter};

    use super::Application;
    use crate::admin::tests::store::MemoryStore;

    #[test]
    fn idy_1_6_the_manifest_and_the_icons_of_another_version_have_their_types() {
        assert_eq!(
            super::media_type_of("assets/ceyx-A.webmanifest"),
            "application/manifest+json"
        );
        assert_eq!(super::media_type_of("assets/ceyx-icon-A.png"), "image/png");
    }

    /// Nothing is condemned.
    struct NoneCondemned;

    impl CondemnedContent for NoneCondemned {
        fn is_condemned(&self, _: &ContentName) -> Result<bool, Failure> {
            Ok(false)
        }
    }

    /// A file of the executable.
    fn file(bytes: &[u8]) -> StaticFile {
        StaticFile {
            media_type: "text/javascript; charset=utf-8".to_owned(),
            policy: ContentPolicy::File,
            bytes: bytes.to_vec(),
            compressed: Vec::new(),
        }
    }

    /// The writer of a test on `store`, with `clock` and `randomness`.
    fn writer<'a>(
        store: &'a MemoryStore,
        clock: &'a ManualClock,
        randomness: &'a ScriptedRandomness,
    ) -> StepWriter<'a> {
        StepWriter {
            store,
            clock,
            randomness,
            server: Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
        }
    }

    /// Whether `application` serves the hashed file `name` of another version from `store`.
    async fn served(application: &Application, store: &MemoryStore, name: &str) -> bool {
        application
            .other_asset(store, name)
            .await
            .unwrap()
            .is_some()
    }

    #[tokio::test]
    async fn adm_11_1_sto_11_7_case_1_a_file_of_another_version_is_served_while_it_is_stored() {
        let store = MemoryStore::default();
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(1_797_584_400_000_000_000));
        let bytes = (0..40_000_u32).map(|index| u8::try_from(index % 251).unwrap());
        let randomness = ScriptedRandomness::new(bytes.collect());
        let writer = writer(&store, &clock, &randomness);
        let older = vec![
            ("assets/index-old.js".to_owned(), b"old".to_vec()),
            (
                "assets/index-old.js.br".to_owned(),
                b"old in brotli".to_vec(),
            ),
            ("assets/index-own.js".to_owned(), b"stored own".to_vec()),
        ];
        store_application(
            &writer,
            &NoneCondemned,
            parse_version("0.2.0").unwrap(),
            &older,
        )
        .await
        .unwrap();
        let application =
            Application::new(file(b"<html>"), [("index-own.js".to_owned(), file(b"own"))]);
        application.refresh(&store).await.unwrap();
        let reply = application
            .other_asset(&store, "index-old.js")
            .await
            .unwrap()
            .unwrap();
        let text = format!("{reply:?}");
        assert!(
            text.contains("Immutable") && text.contains("Brotli"),
            "{text}"
        );
        assert!(!served(&application, &store, "index-own.js").await);
        assert!(!served(&application, &store, "index-old.js.br").await);
        let empty = vec![("assets/index-new.js".to_owned(), b"new".to_vec())];
        let held = store_application(
            &writer,
            &NoneCondemned,
            parse_version("0.4.0").unwrap(),
            &empty,
        )
        .await
        .unwrap();
        let kept = [held.versions()[1].clone()];
        write_bundles(&writer, &held, &kept).await.unwrap().unwrap();
        application.refresh(&store).await.unwrap();
        assert!(!served(&application, &store, "index-old.js").await);
        assert!(served(&application, &store, "index-new.js").await);
    }

    /// The values of an installation with a public address.
    fn values() -> crate::InstallationValues {
        let folder = if cfg!(windows) {
            "'C:\\srv\\ceyx'"
        } else {
            "'/srv/ceyx'"
        };
        let text = format!(
            "[storage]\nfolder = {folder}\n\n[[identity.issuers]]\nid = \"people\"\nissuer = \"https://id.example.com\"\n\
             client_id = \"ceyx\"\nclient_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
             [keys]\nsessions = {{ env = \"CEYX_SESSION_KEY\" }}\n\
             signing = {{ env = \"CEYX_SIGNING_KEY\" }}\n\n\
             [accipiter]\naddress = \"https://accipiter.example.com\"\n\n\
             [server]\naddress = \"https://ceyx.example.com\"\n\
             tls_certificate = {{ file = \"/run/ceyx/certificate.pem\" }}\n\
             tls_key = {{ file = \"/run/ceyx/key.pem\" }}\n"
        );
        let configuration =
            ceyx_configuration::read(&text, &ceyx_configuration::Registry::installation_0_4_0())
                .unwrap();
        crate::InstallationValues::read(&configuration).unwrap()
    }

    #[tokio::test]
    async fn adm_11_1_the_door_serves_a_stored_file_of_another_version_and_not_an_unknown_one() {
        use ceyx_contracts::error::ErrorCode;
        use ceyx_http_server::{Handler, Reply};

        use crate::admin::tests::request;
        use crate::{Brand, WebDoor};

        let store: &'static MemoryStore = Box::leak(Box::default());
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(1_797_584_400_000_000_000));
        let bytes = (0..40_000_u32).map(|index| u8::try_from(index % 251).unwrap());
        let randomness = ScriptedRandomness::new(bytes.collect());
        let writer = writer(store, &clock, &randomness);
        let older = vec![("assets/index-old.js".to_owned(), b"old".to_vec())];
        store_application(
            &writer,
            &NoneCondemned,
            parse_version("0.2.0").unwrap(),
            &older,
        )
        .await
        .unwrap();
        let application =
            Application::new(file(b"<html>"), [("index-own.js".to_owned(), file(b"own"))]);
        application.refresh(store).await.unwrap();
        let door = WebDoor::new(application, Brand::none(), &values()).with_bundles(store);
        let old = door.handle(request("GET", "/assets/index-old.js")).await;
        assert!(format!("{old:?}").contains("Immutable"), "{old:?}");
        let unknown = door
            .handle(request("GET", "/assets/index-00000000.js"))
            .await;
        assert_eq!(
            unknown,
            Reply::failure(Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND))
        );
        let own = door.handle(request("GET", "/assets/index-own.js")).await;
        assert!(format!("{own:?}").contains("File("), "{own:?}");
    }
}
