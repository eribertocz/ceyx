//! The opening of the store a configuration names, one check at a time, in the order of the
//! steps of `ceyx check` (ADM-2.3): `storage.folder`, `storage.proof` and `storage.clock`; and
//! the step `storage.credentials` of `ceyx storage check` (ADM-7.9).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_configuration::Credentials;
use ceyx_contracts::error::Failure;
use ceyx_http_client::HttpClient;

use super::credential_source::CredentialSource;
use super::failures::unavailable;
use super::folder::{FolderUse, LocalFolder};
use super::instance_role::InstanceRole;
use super::named_store::{NamedStore, ObjectStorage};
use super::opened_proof::OpenedProof;
use super::proof::prove_store;
use super::read_only::StoreProof;
use super::s3_store::S3Store;
use super::static_keys::StaticKeys;
use super::web_identity::WebIdentity;
use super::{ObjectStore, StoreFuture};

/// A store opened by a check.
#[derive(Clone)]
pub(super) enum Opened {
    /// The local folder, opened by the step `storage.folder`.
    Folder(Arc<LocalFolder>),
    /// The S3 store, opened by the step `storage.proof` with its first credentials.
    ObjectStorage(Arc<S3Store>),
}

impl Opened {
    /// The store, whichever it is.
    pub(super) fn store(&self) -> Arc<dyn ObjectStore> {
        match self {
            Self::Folder(folder) => Arc::clone(folder) as Arc<dyn ObjectStore>,
            Self::ObjectStorage(store) => Arc::clone(store) as Arc<dyn ObjectStore>,
        }
    }
}

/// The credentials of object storage before the proof: a source, or the file of static keys
/// still to read.
enum PendingSource {
    /// The source, read from the variables.
    Ready(CredentialSource),
    /// The file of static keys (STO-4.17), read when the proof runs.
    File(PathBuf),
}

/// The opening of a [`NamedStore`]: the caller runs [`StoreOpening::open_folder`], then
/// [`StoreOpening::prove`], then [`StoreOpening::check_clock`], each giving its own result, and
/// then holds [`StoreOpening::store`]. A caller that writes nothing runs
/// [`StoreOpening::open_folder`] or [`StoreOpening::obtain_credentials`] instead of the proof.
pub struct StoreOpening {
    /// The store the configuration names.
    named: NamedStore,
    /// The clock port.
    clock: Arc<dyn Clock>,
    /// The randomness port.
    randomness: Arc<dyn Randomness>,
    /// The door of outbound calls, for object storage only.
    http: Option<Arc<HttpClient>>,
    /// The store opened so far.
    opened: Option<Opened>,
}

impl StoreOpening {
    /// The opening of `named` with the ports `clock` and `randomness` and, for object storage,
    /// the client `http`.
    #[must_use]
    pub fn new(
        named: NamedStore,
        clock: Arc<dyn Clock>,
        randomness: Arc<dyn Randomness>,
        http: Option<Arc<HttpClient>>,
    ) -> Self {
        Self {
            named,
            clock,
            randomness,
            http,
            opened: None,
        }
    }

    /// The step `storage.folder` (STO-4.10): opens the local folder for `folder_use`, with the
    /// lock for `ceyx serve` only (STO-4.3). It blocks. `None` on object storage, where the step
    /// does not apply.
    ///
    /// # Errors
    ///
    /// Those of [`LocalFolder::open`], unchanged.
    pub fn open_folder(&mut self, folder_use: FolderUse) -> Option<Result<(), Failure>> {
        let NamedStore::Folder(path) = &self.named else {
            return None;
        };
        let opened = LocalFolder::open(path, Arc::clone(&self.randomness), folder_use);
        Some(opened.map(|folder| self.opened = Some(Opened::Folder(Arc::new(folder)))))
    }

    /// The step `storage.credentials` (ADM-7.9, STO-4.19): on object storage, takes the
    /// credentials of `storage.credentials` as [`StoreOpening::prove`] does, reading the
    /// variables through `variable` now, opens the S3 store and obtains its first credentials.
    /// It writes nothing: no proof. `None` on a local folder, where the step does not apply.
    ///
    /// # Errors
    ///
    /// `CYX_STO_UNAVAILABLE` when a credential cannot be obtained or the file of keys cannot be
    /// read; `CYX_INTERNAL` for object storage without a client.
    pub fn obtain_credentials<'a>(
        &'a mut self,
        variable: &dyn Fn(&str) -> Option<String>,
    ) -> Option<StoreFuture<'a, ()>> {
        let pending = self.pending(variable)?;
        Some(Box::pin(self.open_with(pending)))
    }

    /// The step `storage.proof` (STO-4.2). On object storage it first takes the credentials of
    /// `storage.credentials`, reading the variables through `variable` now, opens the S3 store
    /// and obtains its first credentials (STO-4.7, STO-4.19). A local folder must have passed
    /// [`StoreOpening::open_folder`].
    ///
    /// # Errors
    ///
    /// `CYX_STO_UNAVAILABLE` when a credential cannot be obtained or the file of keys cannot be
    /// read; the failures of [`prove_store`], unchanged; `CYX_INTERNAL` for a folder not opened
    /// or object storage without a client.
    pub fn prove<'a>(
        &'a mut self,
        variable: &dyn Fn(&str) -> Option<String>,
    ) -> StoreFuture<'a, ()> {
        let pending = self.pending(variable);
        Box::pin(async move {
            if let Some(pending) = pending {
                self.open_with(pending).await?;
            }
            let store = self.store().ok_or_else(Failure::internal)?;
            prove_store(&*store, &*self.clock, &*self.randomness).await
        })
    }

    /// The step `storage.clock` (STO-4.5): the difference of the clocks. `None` on a local
    /// folder, which needs no such check.
    ///
    /// # Errors
    ///
    /// Those of [`S3Store::check_clock`], unchanged; `CYX_INTERNAL` before the proof opened the
    /// store.
    pub async fn check_clock(&self) -> Option<Result<Duration, Failure>> {
        match (&self.named, &self.opened) {
            (NamedStore::Folder(_), _) => None,
            (NamedStore::ObjectStorage(_), Some(Opened::ObjectStorage(store))) => {
                Some(store.check_clock().await)
            }
            (NamedStore::ObjectStorage(_), _) => Some(Err(Failure::internal())),
        }
    }

    /// The store opened so far: the folder after its step, the S3 store once its first
    /// credentials are obtained.
    #[must_use]
    pub fn store(&self) -> Option<Arc<dyn ObjectStore>> {
        self.opened.as_ref().map(Opened::store)
    }

    /// The proof a running server makes again of the store opened so far (STO-4.2, STO-4.5):
    /// that of [`StoreOpening::prove`] and, on object storage, that of
    /// [`StoreOpening::check_clock`]. `None` when no store is opened.
    #[must_use]
    pub fn running_proof(&self) -> Option<Arc<dyn StoreProof>> {
        self.opened.as_ref().map(|opened| {
            Arc::new(OpenedProof {
                opened: opened.clone(),
                clock: Arc::clone(&self.clock),
                randomness: Arc::clone(&self.randomness),
            }) as Arc<dyn StoreProof>
        })
    }

    /// The source of the credentials of object storage, its variables read through `variable`;
    /// `None` on a local folder.
    fn pending(
        &self,
        variable: &dyn Fn(&str) -> Option<String>,
    ) -> Option<Result<PendingSource, Failure>> {
        match &self.named {
            NamedStore::Folder(_) => None,
            NamedStore::ObjectStorage(object) => Some(pending_source(object, variable)),
        }
    }

    /// Resolves `pending`, opens the S3 store with its source and obtains its first
    /// credentials.
    async fn open_with(&mut self, pending: Result<PendingSource, Failure>) -> Result<(), Failure> {
        let source = resolve(pending?).await?;
        self.open_object_storage(source).await
    }

    /// Opens the S3 store of the configuration with `source` and obtains its first credentials
    /// (STO-4.19).
    async fn open_object_storage(&mut self, source: CredentialSource) -> Result<(), Failure> {
        let NamedStore::ObjectStorage(object) = &self.named else {
            return Err(Failure::internal());
        };
        let http = self.http.clone().ok_or_else(Failure::internal)?;
        let store = S3Store::new(
            object.location.clone(),
            source,
            http,
            Arc::clone(&self.clock),
            Arc::clone(&self.randomness),
        );
        store.obtain_first_credentials().await?;
        self.opened = Some(Opened::ObjectStorage(Arc::new(store)));
        Ok(())
    }
}

/// The source of `object`'s credentials, its variables read through `variable` (STO-4.7).
fn pending_source(
    object: &ObjectStorage,
    variable: &dyn Fn(&str) -> Option<String>,
) -> Result<PendingSource, Failure> {
    let source = match &object.credentials {
        Credentials::Environment => {
            CredentialSource::StaticKeys(StaticKeys::from_environment(variable)?)
        }
        Credentials::File(path) => return Ok(PendingSource::File(path.clone())),
        Credentials::WebIdentity => CredentialSource::WebIdentity(WebIdentity::from_environment(
            object.token_service.clone(),
            variable,
        )),
        Credentials::Instance => {
            CredentialSource::InstanceRole(InstanceRole::from_environment(variable))
        }
    };
    Ok(PendingSource::Ready(source))
}

/// The source of `pending`, reading the file of static keys whole when it names one
/// (STO-4.17).
///
/// # Errors
///
/// `CYX_STO_UNAVAILABLE` when the file cannot be read, is not UTF-8 or is not two lines of keys.
async fn resolve(pending: PendingSource) -> Result<CredentialSource, Failure> {
    match pending {
        PendingSource::Ready(source) => Ok(source),
        PendingSource::File(path) => {
            let bytes = tokio::fs::read(&path).await.map_err(|_| unavailable())?;
            let text = String::from_utf8(bytes).map_err(|_| unavailable())?;
            Ok(CredentialSource::StaticKeys(StaticKeys::from_file_text(
                &text,
            )?))
        }
    }
}
