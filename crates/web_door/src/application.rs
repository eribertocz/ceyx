//! The browser application as it was built (CON-27.3, ADM-8.7): its entry document, the same
//! for every screen path, and its static files, each with its hash in its name.

use std::collections::BTreeMap;

use ceyx_http_server::{Caching, ContentPolicy, Reply, ReplyBody, StaticFile, Status};

/// The files of the browser application inside the executable (ADM-8.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Application {
    /// The entry document.
    entry_document: StaticFile,
    /// The static files by their name, the `{file}` of `GET /assets/{file}`.
    assets: BTreeMap<String, StaticFile>,
}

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
        }
    }

    /// The answer of a screen path: the entry document, revalidated at every load (ADM-8.7).
    pub(crate) fn entry(&self) -> Reply {
        Reply::new(Status::Ok, ReplyBody::File(self.entry_document.clone()))
            .with_caching(Caching::Revalidate)
    }

    /// The answer of `GET /assets/{file}` for the file named `name`, cached for a year
    /// (ADM-8.7); `None` when the application has no such file.
    pub(crate) fn asset(&self, name: &str) -> Option<Reply> {
        let file = self.assets.get(name)?.clone();
        Some(Reply::new(Status::Ok, ReplyBody::File(file)).with_caching(Caching::Immutable))
    }
}
