//! The step `brand.store` of `ceyx serve` (ADM-7.13, ADM-10.1, CON-47.1): the files of the
//! brand stored as content and named in the resources sequence, written with the feed identity
//! the server registers.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use ceyx_clock_and_randomness::{ManualClock, WallTime};
use ceyx_contracts::generated::Uuid;
use ceyx_crypto::sha256;
use ceyx_images::clean_logo;
use ceyx_storage::resources::{BrandResources, read_resources, write_resources};
use ceyx_storage::sequence::{ContentName, StepWriter};
use ceyx_storage::store::{FolderUse, LocalFolder, ObjectName, ObjectStore, ReadOutcome};

use super::super::brand_files::{logo_png, logo_png_of_height, typeface_woff2};
use super::super::{START_NANOSECONDS, file, randomness, store_folder};
use super::{CHECK_PASSES, Door, configuration, secrets, serve};
use crate::ExitStatus;

/// The lines of a start with a `brand` table whose steps all pass.
fn brand_passes() -> String {
    format!(
        "{CHECK_PASSES}ok brand\nok brand.store\nok server.register\nok server.listen\npassed\n"
    )
}

/// Writes `bytes` to the file `name` of the folder of these tests, and gives its path.
pub(super) fn binary_file(name: &str, bytes: &[u8]) -> PathBuf {
    let path = file(name, "");
    std::fs::write(&path, bytes).unwrap();
    path
}

/// The table `brand` naming the files `logos` (light, then dark) and `typefaces`.
pub(super) fn brand_table(logos: &[&Path], typefaces: &[&Path]) -> String {
    let mut text = String::from("\n[brand]\n");
    for (key, path) in ["logo_light", "logo_dark"].iter().zip(logos) {
        let _ = writeln!(text, "{key} = '{}'", path.display());
    }
    if !typefaces.is_empty() {
        let items: Vec<String> = typefaces
            .iter()
            .map(|path| format!("'{}'", path.display()))
            .collect();
        let _ = writeln!(text, "typeface = [{}]", items.join(", "));
    }
    text
}

/// Runs `work` to its end on a runtime of its own.
fn block<T>(work: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(work)
}

/// The store folder `folder`, opened for a command: no lock.
fn opened(folder: &Path) -> LocalFolder {
    LocalFolder::open(folder, randomness(), FolderUse::Command).unwrap()
}

/// The content name of `bytes`, generation 0.
fn name_of(bytes: &[u8]) -> ContentName {
    ContentName::new(sha256(bytes), 0).unwrap()
}

/// The content name of the logo `bytes` as it is stored: written again by Images.
fn logo_name(bytes: &[u8]) -> ContentName {
    name_of(clean_logo(bytes).unwrap().file())
}

/// Whether the content `name` is in `store`.
fn has_content(store: &dyn ObjectStore, name: &ContentName) -> bool {
    let object: ObjectName = name.object_name().unwrap();
    matches!(
        block(store.read(&object, 2_000_000)).unwrap(),
        ReadOutcome::Found(_)
    )
}

/// The step files of the resources sequence of the store folder `folder`, sorted.
fn resources_steps(folder: &Path) -> Vec<PathBuf> {
    let root = folder.join("resources");
    let Ok(blocks) = std::fs::read_dir(&root) else {
        return Vec::new();
    };
    let mut steps: Vec<PathBuf> = blocks
        .flat_map(|block| std::fs::read_dir(block.unwrap().path()).unwrap())
        .map(|step| step.unwrap().path())
        .collect();
    steps.sort();
    steps
}

/// The text of the field `server` of the step file `path`.
fn server_of(path: &Path) -> String {
    let text = std::fs::read_to_string(path).unwrap();
    let start = text.find("\"server\":\"").unwrap() + "\"server\":\"".len();
    text[start..start + 36].to_owned()
}

#[test]
fn adm_7_13_adm_10_1_test_case_16_a_brand_table_stores_its_files_and_names_them_with_the_feed_identity()
 {
    let folder = store_folder("serve-brand");
    let light = logo_png();
    let dark = logo_png_of_height(80);
    let regular = typeface_woff2();
    let paths = [
        binary_file("serve-brand-light.png", &light),
        binary_file("serve-brand-dark.png", &dark),
        binary_file("serve-brand-regular.woff2", &regular),
        binary_file("serve-brand-bold.woff2", &regular),
    ];
    let table = brand_table(&[&paths[0], &paths[1]], &[&paths[2], &paths[3]]);
    let path = configuration("serve-brand", &folder, &table);
    let door = Door::default();
    let (output, status) = serve(&path, &secrets(), Some(&door));
    assert_eq!(output, brand_passes());
    assert_eq!(status, ExitStatus::Passed);
    let store = opened(&folder);
    let expected = BrandResources {
        logo_light: Some(logo_name(&light)),
        logo_dark: Some(logo_name(&dark)),
        typefaces: vec![name_of(&regular), name_of(&regular)],
    };
    let read = block(read_resources(&store)).unwrap();
    assert_eq!(read.brand(), Some(&expected));
    for name in [
        expected.logo_light,
        expected.logo_dark,
        Some(expected.typefaces[0]),
    ] {
        assert!(has_content(&store, &name.unwrap()));
    }
    let steps = resources_steps(&folder);
    assert_eq!(steps.len(), 1);
    let registered = door.starts.lock().unwrap()[0].0.clone();
    assert_eq!(server_of(&steps[0]), registered);
}

#[test]
fn adm_7_13_a_file_named_in_the_last_step_is_not_written_again_and_no_step_is_created() {
    let folder = store_folder("serve-brand-same");
    let light = logo_png();
    let logo = binary_file("serve-brand-same.png", &light);
    let listed = BrandResources {
        logo_light: Some(logo_name(&light)),
        ..BrandResources::default()
    };
    let store = opened(&folder);
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS));
    let randomness = randomness();
    let writer = StepWriter {
        store: &store,
        clock: &clock,
        randomness: randomness.as_ref(),
        server: Uuid::parse("01938f2a-0000-7000-8000-000000000016").unwrap(),
    };
    let read = block(read_resources(&store)).unwrap();
    block(write_resources(&writer, read, &listed)).unwrap();
    let path = configuration("serve-brand-same", &folder, &brand_table(&[&logo], &[]));
    let (output, _) = serve(&path, &secrets(), Some(&Door::default()));
    assert_eq!(output, brand_passes());
    assert_eq!(resources_steps(&folder).len(), 1);
    let named = listed.logo_light.unwrap();
    assert!(
        !has_content(&store, &named),
        "named in the last step: not written again"
    );
}

#[test]
fn adm_7_13_a_list_that_differs_from_the_last_step_creates_a_step() {
    let folder = store_folder("serve-brand-other");
    let light = logo_png();
    let logo = binary_file("serve-brand-other.png", &light);
    let store = opened(&folder);
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS));
    let randomness = randomness();
    let writer = StepWriter {
        store: &store,
        clock: &clock,
        randomness: randomness.as_ref(),
        server: Uuid::parse("01938f2a-0000-7000-8000-000000000017").unwrap(),
    };
    let read = block(read_resources(&store)).unwrap();
    block(write_resources(&writer, read, &BrandResources::default())).unwrap();
    let path = configuration("serve-brand-other", &folder, &brand_table(&[&logo], &[]));
    let (output, _) = serve(&path, &secrets(), Some(&Door::default()));
    assert_eq!(output, brand_passes());
    assert_eq!(resources_steps(&folder).len(), 2);
    let read = block(read_resources(&store)).unwrap();
    let named = read.brand().unwrap().logo_light.unwrap();
    assert_eq!(named, logo_name(&light));
    assert!(has_content(&store, &named));
}

#[test]
fn adm_7_13_without_a_brand_table_the_resources_sequence_is_untouched() {
    let folder = store_folder("serve-brand-none");
    let path = configuration("serve-brand-none", &folder, "");
    let (_, status) = serve(&path, &secrets(), Some(&Door::default()));
    assert_eq!(status, ExitStatus::Passed);
    assert!(resources_steps(&folder).is_empty());
}

#[test]
fn adm_7_13_a_brand_that_cannot_be_stored_fails_brand_store_and_skips_the_later_steps() {
    let logo = binary_file("serve-brand-unstored.png", &logo_png());
    let folder = store_folder("serve-brand-unstored");
    std::fs::write(folder.join("resources"), b"not a folder").unwrap();
    let path = configuration("serve-brand-unstored", &folder, &brand_table(&[&logo], &[]));
    let door = Door::default();
    let (output, status) = serve(&path, &secrets(), Some(&door));
    assert!(
        output.starts_with(&format!("{CHECK_PASSES}ok brand\nFAIL brand.store CYX_")),
        "{output}"
    );
    assert!(
        output.ends_with("\nskip server.register\nskip server.listen\nfailed\n"),
        "{output}"
    );
    assert_eq!(status, ExitStatus::Failed);
    assert!(door.starts.lock().unwrap().is_empty());
}
