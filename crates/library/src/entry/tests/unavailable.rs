//! Every act and read over a store that becomes unavailable at each of its operations in turn:
//! the failure is the store's own, or the activity log's when the record cannot be written,
//! never another code and never a panic (ERR-1.1, STO-1.1).

use ceyx_roles::Level;

use super::{NoUses, dashboard, folder, id, on, seed};
use crate::entry::{EntryChange, EntryRequest, read_entry_for, run_entry_act};
use crate::folder::tests::{Someone, World};
use crate::folder::{
    GrantsRequest, TreeRequest, personal_folder_id, read_folder, run_tree_act, set_grants,
    try_move_folder, try_set_grants,
};

/// Runs `$act` on a new world prepared by `$setup`, its store unavailable after 0, 1, 2…
/// operations, until it succeeds; every failure before is `CYX_STO_UNAVAILABLE`, or
/// `CYX_ACT_UNAVAILABLE` when it is the record that cannot be written.
macro_rules! sweep {
    ($world:ident, $prepared:ident = $setup:expr, $act:expr) => {{
        let mut operations = 0_usize;
        loop {
            let $world = World::new().await;
            let $prepared = $setup;
            $world.store.fail_after(Some(operations));
            let result = $act;
            $world.store.fail_after(None);
            match result {
                Ok(_) => break,
                Err(failure) => assert!(
                    ["CYX_STO_UNAVAILABLE", "CYX_ACT_UNAVAILABLE"].contains(&failure.code_text()),
                    "after {operations} operations: {failure:?}"
                ),
            }
            operations += 1;
            assert!(operations < 2_000, "the act never succeeds");
        }
    }};
}

/// What the acts are made on: the shared folder `Sales`, which `sales` may edit, with the
/// dashboard `d_a`, and the states of both.
struct Prepared {
    /// The folder.
    sales: ceyx_contracts::document::Identifier,
    /// The state of the folder.
    folder_on: ceyx_contracts::generated::Identity,
    /// The state of the entry.
    entry_on: ceyx_contracts::generated::Identity,
}

/// Prepares `world` for the acts.
async fn prepared(world: &World) -> Prepared {
    let sales = folder(world, "Sales", &[("sales", Level::Edit)]).await;
    seed(
        world,
        &dashboard("d_a", "Margin", &sales, &Someone::administrator()),
    )
    .await;
    Prepared {
        folder_on: world.on(&sales).await,
        entry_on: on(world, &id("d_a")).await,
        sales,
    }
}

#[tokio::test]
async fn err_1_1_the_acts_on_an_entry_answer_the_failure_of_the_store() {
    let admin = Someone::administrator();
    let author = Someone::author("ana", &["sales"]);
    sweep!(world, ready = prepared(&world).await, {
        let request = EntryRequest {
            entry: id("d_a"),
            on: ready.entry_on.clone(),
            change: EntryChange::Delete,
        };
        run_entry_act(world.acts(), &admin.requester(), &request, &NoUses).await
    });
    let own = personal_folder_id(&author.owner()).unwrap();
    sweep!(world, ready = prepared(&world).await, {
        let request = EntryRequest {
            entry: id("d_a"),
            on: ready.entry_on.clone(),
            change: EntryChange::Move {
                folder: own.clone(),
            },
        };
        run_entry_act(world.acts(), &author.requester(), &request, &NoUses).await
    });
    sweep!(world, _ready = prepared(&world).await, {
        read_entry_for(world.reading(), &admin.viewer(), &id("d_a"), &NoUses).await
    });
}

#[tokio::test]
async fn err_1_1_the_acts_on_a_folder_answer_the_failure_of_the_store() {
    let admin = Someone::administrator();
    sweep!(world, ready = prepared(&world).await, {
        let request = TreeRequest::Delete {
            folder: ready.sales.clone(),
            on: ready.folder_on.clone(),
        };
        run_tree_act(world.acts(), &admin.requester(), &request).await
    });
    sweep!(world, ready = prepared(&world).await, {
        let request = GrantsRequest {
            folder: ready.sales.clone(),
            on: ready.folder_on.clone(),
            grants: Vec::new(),
        };
        set_grants(world.acts(), &admin.requester(), &world.declared, &request).await
    });
    sweep!(world, ready = prepared(&world).await, {
        let request = GrantsRequest {
            folder: ready.sales.clone(),
            on: ready.folder_on.clone(),
            grants: Vec::new(),
        };
        try_set_grants(world.acts(), &admin.requester(), &world.declared, &request).await
    });
    sweep!(world, ready = prepared(&world).await, {
        try_move_folder(
            world.acts(),
            &admin.requester(),
            &ready.sales,
            &ready.folder_on,
            None,
        )
        .await
    });
    sweep!(world, ready = prepared(&world).await, {
        read_folder(world.reading(), &admin.viewer(), &ready.sales).await
    });
}

#[tokio::test]
async fn err_1_1_an_import_answers_the_failure_of_the_store() {
    let plain = include_bytes!(
        "../../../../../contracts/examples/ceyx.dashboard/sales_2026_shortened.json"
    );
    let entries = [ceyx_archive::Entry {
        name: "dashboard.json".to_owned(),
        bytes: plain.to_vec(),
    }];
    let file = ceyx_archive::write_archive(std::io::Cursor::new(Vec::new()), &entries)
        .unwrap()
        .into_inner();
    let admin = Someone::administrator();
    sweep!(world, ready = prepared(&world).await, {
        let slots = crate::import::ImportSlots::new(2);
        let request = crate::import::ImportRequest {
            file: &file,
            folder: Some(&ready.sales),
        };
        crate::import::run_import(world.acts(), &admin.requester(), &slots, request, &NoUses)
            .await
            .map_err(|refusal| refusal.failure)
    });
}
