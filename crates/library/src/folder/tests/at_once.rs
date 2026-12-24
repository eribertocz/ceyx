//! Acts on folders at once (CON-17.9): each is done, or answers `CYX_STO_UNAVAILABLE` with
//! nothing done; nobody is told that somebody changed a folder that nobody changed.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_storage::act::TRIED_FOR;
use ceyx_storage::person::{ForgottenFolder, trash_personal_folder};
use ceyx_storage::sequence::StepWriter;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};
use ceyx_storage::tree::TreeChange;
use tokio::task::JoinSet;

use super::personal::Unrecorded;
use super::{Someone, World, code, kept};
use crate::entry::store_personal_folder;
use crate::folder::{
    FolderActs, FolderPlace, TreeRequest, day_of, new_personal_folder, personal_folder_id,
    read_place, run_tree_act,
};
use crate::trash::trash_time;

/// The time the slow store takes more for each request.
const SLOWER: Duration = Duration::from_millis(900);

/// The store of a world, each request of which takes [`SLOWER`] of its clock.
struct Slow(&'static World);

impl Slow {
    /// Waits the time of a request.
    async fn wait(&self) {
        self.0.clock.sleep(SLOWER).await;
    }
}

impl ObjectStore for Slow {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            self.wait().await;
            self.0.store.create(name, body).await
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, maximum: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            self.wait().await;
            self.0.store.read(name, maximum).await
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            self.wait().await;
            self.0.store.list(prefix).await
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.0.store.delete(name)
    }
}

/// `acts` of `world`, its steps written through `store`.
pub(super) fn through(
    world: &World,
    acts: FolderActs<'static>,
    store: &'static dyn ObjectStore,
) -> FolderActs<'static> {
    let mut acts = acts;
    acts.reading.store = store;
    acts.writer = kept(StepWriter {
        store,
        clock: world.clock,
        randomness: world.writer.randomness,
        server: world.writer.server.clone(),
    });
    acts
}

/// The rename of `folder` to `name` on its state in storage.
async fn rename(world: &World, folder: &Identifier, name: String) -> TreeRequest {
    TreeRequest::Rename {
        folder: folder.clone(),
        on: world.on(folder).await,
        name,
    }
}

/// Runs `test` on one thread, with one more for blocking work.
fn on_one_thread(test: impl Future<Output = ()>) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .max_blocking_threads(1)
        .build();
    runtime.unwrap().block_on(test);
}

/// Runs `people` to their end, the clock of `world` moved whenever all of them wait.
async fn run_all<T: 'static>(world: &World, mut people: JoinSet<T>) -> Vec<T> {
    let mut ended = Vec::new();
    loop {
        // Every task runs until it waits for the clock: the parts read on the one thread for
        // blocking work are done once a work given after them is, and what each lets its task ask
        // of the store waits for the clock.
        for _ in 0..3 {
            tokio::task::spawn_blocking(|| ()).await.unwrap();
            for _ in 0..50 {
                tokio::task::yield_now().await;
            }
        }
        while let Some(one) = people.try_join_next() {
            ended.push(one.unwrap());
        }
        if people.is_empty() {
            return ended;
        }
        world.clock.advance(Duration::from_millis(10));
    }
}

/// Three people who each rename a folder of their own four times without pause, each through the
/// server `servers` gives, with the store that takes 900 ms more.
async fn three_people(servers: Vec<FolderActs<'static>>, world: &'static World) -> Vec<Failure> {
    let admin = Someone::administrator();
    let mut people = JoinSet::new();
    for (person, acts) in servers.into_iter().enumerate() {
        let folder = world
            .create(&admin, None, &format!("Folder {person}"))
            .await;
        people.spawn(async move {
            let who = Someone::administrator();
            let mut refused = Vec::new();
            for turn in 0..4 {
                let name = format!("Folder {person} named {turn}");
                let request = rename(world, &folder, name.clone()).await;
                let done = run_tree_act(acts, &who.requester(), &request).await;
                let named = world.read(&who, &folder).await.unwrap().name;
                assert_eq!(done.is_ok(), named == name, "done, or nothing done");
                refused.extend(done.err());
            }
            refused
        });
    }
    run_all(world, people).await.into_iter().flatten().collect()
}

#[test]
fn con_17_9_test_case_35_three_people_on_one_server_with_a_slow_store_are_all_done() {
    on_one_thread(async {
        let world = kept(World::new().await);
        let acts = through(world, world.acts(), kept(Slow(world)));
        let refused = three_people(vec![acts; 3], world).await;
        assert_eq!(
            refused,
            [],
            "the acts of one server never take each other's step"
        );
    });
}

#[test]
fn con_17_9_test_case_35_three_people_on_three_servers_are_done_or_answered_unavailable() {
    on_one_thread(async {
        let world = kept(World::new().await);
        let slow = kept(Slow(world));
        let servers = (0..3).map(|_| through(world, world.acts_of_another(), slow));
        for refused in three_people(servers.collect(), world).await {
            assert_eq!(refused.code_text(), "CYX_STO_UNAVAILABLE");
        }
    });
}

/// The store of a world where another server takes the first steps of the tree.
struct Taken {
    /// The world.
    world: &'static World,
    /// How many steps it takes.
    most: usize,
    /// The steps taken.
    count: AtomicUsize,
}

impl ObjectStore for Taken {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let number = self.count.load(Ordering::SeqCst);
            if name.as_str().starts_with("folders/") && number < self.most {
                self.count.store(number + 1, Ordering::SeqCst);
                let request = TreeRequest::Create {
                    parent: None,
                    name: format!("Other {}", self.world.steps("folders")),
                };
                let who = Someone::administrator();
                run_tree_act(self.world.acts_of_another(), &who.requester(), &request).await?;
            }
            self.world.store.create(name, body).await
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, maximum: u64) -> StoreFuture<'a, ReadOutcome> {
        self.world.store.read(name, maximum)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.world.store.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.world.store.delete(name)
    }
}

#[test]
fn con_17_9_an_act_that_always_loses_its_step_ends_unavailable_with_nothing_done() {
    on_one_thread(async {
        let world = kept(World::new().await);
        let admin = Someone::administrator();
        let sales = world.create(&admin, None, "Sales").await;
        let request = rename(world, &sales, "Revenue".to_owned()).await;
        let store = kept(Taken {
            world,
            most: usize::MAX,
            count: AtomicUsize::new(0),
        });
        let acts = through(world, world.acts(), store);
        let began = world.clock.monotonic();
        let mut one = JoinSet::new();
        one.spawn(async move {
            let who = Someone::administrator();
            run_tree_act(acts, &who.requester(), &request).await
        });
        let ended = run_all(world, one).await.pop().unwrap();
        assert_eq!(code(ended), "CYX_STO_UNAVAILABLE");
        let passed = world.clock.monotonic().duration_since(began).unwrap();
        assert!(passed >= TRIED_FOR, "{passed:?}");
        assert!(passed < TRIED_FOR + Duration::from_secs(1), "{passed:?}");
        assert!(store.count.load(Ordering::SeqCst) > 3);
        assert_eq!(world.read(&admin, &sales).await.unwrap().name, "Sales");
    });
}

#[test]
fn con_17_9_the_folders_an_import_stores_and_a_forgotten_person_leaves_are_tried_again() {
    on_one_thread(async {
        let world = kept(World::new().await);
        let store = kept(Taken {
            world,
            most: 5,
            count: AtomicUsize::new(0),
        });
        let acts = through(world, world.acts(), store);
        let ana = Someone::author("ana", &["bi-authors"]);
        let owner = ana.owner();
        let id = personal_folder_id(&owner).unwrap();
        let day = day_of(world.clock.wall_time()).unwrap();
        let personal = new_personal_folder(id.clone(), &owner, "Ana".to_owned(), day);
        let mut one = JoinSet::new();
        one.spawn(async move {
            let tree = acts.reading.tree().await.unwrap();
            store_personal_folder(&acts, &tree, &TreeChange::Create(personal)).await
        });
        assert_eq!(run_all(world, one).await, [Ok(())]);
        assert_eq!(store.count.swap(0, Ordering::SeqCst), 5);

        let mut one = JoinSet::new();
        one.spawn(async move {
            let time = trash_time(world.clock.wall_time(), acts.keep_trash, owner.clone()).unwrap();
            let folder = ForgottenFolder {
                forms: acts.reading.forms,
                condemned: acts.condemned,
                levels: acts.levels,
                time: &time,
            };
            trash_personal_folder(acts.writer, &owner, folder, &Unrecorded).await
        });
        assert_eq!(run_all(world, one).await, [Ok(Some(id.clone()))]);
        assert_eq!(store.count.load(Ordering::SeqCst), 5);
        assert!(world.tree().await.folder(&id).unwrap().in_trash());
    });
}

/// How long the slow store takes to say where a folder `depth` levels deep is, on the clock of a
/// world of its own, with a grant on every level.
async fn time_to_place(depth: usize) -> Duration {
    let world = kept(World::new().await);
    let admin = Someone::administrator();
    let mut folder = world.create(&admin, None, "Top").await;
    for level in 1..depth {
        folder = world
            .create(&admin, Some(&folder), &format!("Level {level}"))
            .await;
    }
    let tree = world.tree().await;
    let store: &'static Slow = kept(Slow(world));
    let start = world.clock.monotonic();
    let mut reading = JoinSet::new();
    reading.spawn(async move { read_place(store, &tree, &folder).await.unwrap() });
    let place = run_all(world, reading).await.remove(0);
    assert!(matches!(place, FolderPlace::Shared(grants) if grants.len() == depth));
    world.clock.monotonic().duration_since(start).unwrap()
}

#[test]
fn prf_8_4_a_folder_eight_levels_deep_is_placed_as_soon_as_one_at_the_top() {
    on_one_thread(async {
        assert_eq!(time_to_place(8).await, time_to_place(1).await);
    });
}
