//! What does not depend on the load of the machine (PRF-8.3): the requests to the store of each
//! act of the library, and the memory the index holds for each item.

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Identity;
use ceyx_index::library::LibraryIndex;
use ceyx_library::entry::{EntryChange, EntryRequest, read_entry, run_entry_act};
use ceyx_library::folder::{GrantsRequest, TreeRequest, read_folder, run_tree_act, set_grants};
use ceyx_library::import::{ImportRequest, ImportSlots, run_import};
use ceyx_roles::{Grant, Level};

use crate::counted_store::CountedStore;
use crate::items::{ItemSize, ItemTexts, file_of};
use crate::library::{LibraryServer, NoUses, NoneCondemned, kept};
use crate::library_data::LibraryData;
use crate::measured::Measured;
use crate::people::{Someone, team};

/// A server whose requests are counted, and the administrator who asks it.
struct Counter {
    /// The store.
    store: &'static CountedStore,
    /// The server.
    server: LibraryServer,
    /// Who asks.
    who: Someone,
}

/// The act of a record on the entries.
type OnEntry<'a> = (&'static str, EntryChange, &'a Identifier);

/// The act of a record on the folders, made of the folder and its state.
type OnFolder = (&'static str, fn(Identifier, Identity) -> TreeRequest);

impl Counter {
    /// The requests made since `before`, as the record `name`.
    fn since(&self, name: &'static str, before: u64) -> Measured {
        // A count of requests is far under the whole numbers a float holds.
        #[expect(clippy::cast_precision_loss, reason = "a count of a few requests")]
        let requests = (self.store.requests() - before) as f64;
        Measured::count(name, "requests", requests)
    }

    /// The state of the folder `id`, which the next act on it names.
    async fn identity_of(&self, id: &Identifier) -> Result<Identity, Failure> {
        let requester = self.who.requester(&self.server)?;
        let read = read_folder(self.server.acts().reading, &requester.viewer, id).await?;
        Ok(read.identity)
    }

    /// Runs the act of a tree `request`, counted as `name`.
    async fn tree(
        &self,
        name: &'static str,
        request: &TreeRequest,
    ) -> Result<(Measured, Identifier), Failure> {
        let requester = self.who.requester(&self.server)?;
        let before = self.store.requests();
        let id = run_tree_act(self.server.acts(), &requester, request).await?;
        Ok((self.since(name, before), id))
    }

    /// Imports the file of `data` into `folder`, counted.
    async fn import(
        &self,
        data: &LibraryData,
        folder: &Identifier,
    ) -> Result<(Measured, Identifier), Failure> {
        let texts = ItemTexts::new(
            &data.words,
            self.server.writer.randomness,
            ItemSize::Reference,
        );
        let file = file_of(&texts?)?;
        let import = ImportRequest {
            file: &file,
            folder: Some(folder),
        };
        let (slots, requester) = (ImportSlots::new(1), self.who.requester(&self.server)?);
        let before = self.store.requests();
        let made = run_import(self.server.acts(), &requester, &slots, import, &NoUses);
        let made = made.await.map_err(|refused| refused.failure)?;
        Ok((self.since("requests.import", before), made.id))
    }

    /// Runs `change` on the entry `id`, counted as `name`.
    async fn entry(&self, (name, change, id): OnEntry<'_>) -> Result<Measured, Failure> {
        let stored = read_entry(self.server.store, id).await?;
        let request = EntryRequest {
            entry: id.clone(),
            on: stored.ok_or_else(Failure::internal)?.identity,
            change,
        };
        let requester = self.who.requester(&self.server)?;
        let before = self.store.requests();
        run_entry_act(self.server.acts(), &requester, &request, &NoUses).await?;
        Ok(self.since(name, before))
    }

    /// Shares `folder` with another team, counted.
    async fn share(&self, folder: &Identifier) -> Result<Measured, Failure> {
        let request = GrantsRequest {
            folder: folder.clone(),
            on: self.identity_of(folder).await?,
            grants: vec![Grant {
                group: team(1),
                level: Level::View,
            }],
        };
        let requester = self.who.requester(&self.server)?;
        let before = self.store.requests();
        set_grants(
            self.server.acts(),
            &requester,
            &self.server.declared,
            &request,
        )
        .await?;
        Ok(self.since("requests.set_grants", before))
    }

    /// Every act on the entry `id`, which is moved into `other`, each counted.
    async fn entry_acts(
        &self,
        id: &Identifier,
        other: &Identifier,
    ) -> Result<Vec<Measured>, Failure> {
        let name = "Measured again".to_owned();
        let rename = EntryChange::Rename {
            name: name.clone(),
            description: None,
        };
        let into = EntryChange::Move {
            folder: other.clone(),
        };
        let acts = [
            ("requests.rename", rename),
            (
                "requests.set_tags",
                EntryChange::SetTags { tags: vec![name] },
            ),
            ("requests.move", into),
            ("requests.endorse", EntryChange::Endorse),
            (
                "requests.remove_endorsement",
                EntryChange::RemoveEndorsement,
            ),
            ("requests.delete", EntryChange::Delete),
            ("requests.recover", EntryChange::Recover),
        ];
        let mut counts = Vec::with_capacity(acts.len());
        for (name, change) in acts {
            counts.push(self.entry((name, change, id)).await?);
        }
        Ok(counts)
    }

    /// Every act on a folder made in `home` and moved into `other`, each counted.
    async fn folder_acts(
        &self,
        home: &Identifier,
        other: &Identifier,
    ) -> Result<Vec<Measured>, Failure> {
        let create = TreeRequest::Create {
            parent: Some(home.clone()),
            name: "Measured".to_owned(),
        };
        let (created, folder) = self.tree("requests.create_folder", &create).await?;
        let moved = TreeRequest::Move {
            folder: folder.clone(),
            on: self.identity_of(&folder).await?,
            parent: Some(other.clone()),
        };
        let (moved, _) = self.tree("requests.move_folder", &moved).await?;
        let mut counts = vec![created, moved, self.share(&folder).await?];
        let others: [OnFolder; 3] = [
            ("requests.rename_folder", |folder, on| TreeRequest::Rename {
                folder,
                on,
                name: "Measured again".to_owned(),
            }),
            ("requests.delete_folder", |folder, on| TreeRequest::Delete {
                folder,
                on,
            }),
            ("requests.recover_folder", |folder, on| {
                TreeRequest::Recover { folder, on }
            }),
        ];
        for (name, request) in others {
            let request = request(folder.clone(), self.identity_of(&folder).await?);
            counts.push(self.tree(name, &request).await?.0);
        }
        Ok(counts)
    }
}

/// The requests to the store of each act of the library, each made once on `data` by a server
/// that made an act before: one that is ready has read the tree, which is of no act.
///
/// # Errors
///
/// The failure of an act.
pub(crate) async fn count_requests(data: &LibraryData) -> Result<Vec<Measured>, Failure> {
    let store: &'static CountedStore = kept(CountedStore::new(data.store));
    let (clock, randomness) = (data.server.writer.clock, data.server.writer.randomness);
    let counter = Counter {
        store,
        server: LibraryServer::start(store, clock, randomness, kept(NoneCondemned)).await?,
        who: Someone::administrator(),
    };
    let mut places = data.folders.iter().rev();
    let (Some(home), Some(other)) = (places.next(), places.next()) else {
        return Err(Failure::internal());
    };
    counter.import(data, home).await?;
    let (imported, entry) = counter.import(data, home).await?;
    let mut counts = vec![imported];
    counts.extend(counter.entry_acts(&entry, other).await?);
    counts.extend(counter.folder_acts(home, other).await?);
    Ok(counts)
}

/// The memory `index`, built of `data`, holds for each item, by its own count (STO-12.22), as the
/// record `name`.
///
/// # Errors
///
/// The failure of the index.
pub(crate) fn memory_per_item(
    name: &'static str,
    data: &LibraryData,
    index: &LibraryIndex,
) -> Result<Measured, Failure> {
    #[expect(clippy::cast_precision_loss, reason = "bytes and items under 2^52")]
    let bytes = index.memory_bytes()? as f64 / data.items as f64;
    Ok(Measured::count(name, "bytes", bytes))
}
