//! The tests of the bundles (CON-59, CON-60, STO-11.7), with the fake store of the sequences.

mod at_once;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{Instant, Uuid};

use super::body::{files_bytes, files_of};
use super::{
    StoredFile, StoredVersion, Version, parse_version, read_bundles, read_file, read_files,
    store_application, write_bundles,
};
use crate::removal::CondemnedContent;
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{ContentName, StepWriter};
use crate::store::ObjectStore;

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// Nothing is condemned.
struct NoneCondemned;

impl CondemnedContent for NoneCondemned {
    fn is_condemned(&self, _name: &ContentName) -> Result<bool, Failure> {
        Ok(false)
    }
}

/// The clock and randomness of one test server.
struct Ports {
    /// The clock.
    clock: ManualClock,
    /// The randomness.
    randomness: ScriptedRandomness,
}

impl Ports {
    /// The ports of a server.
    fn new() -> Self {
        let bytes = (0..40_000_u32)
            .map(|index| u8::try_from((index * 7) % 251).unwrap())
            .collect();
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            randomness: ScriptedRandomness::new(bytes),
        }
    }

    /// The writer of this server on `store`.
    fn writer<'a>(&'a self, store: &'a dyn ObjectStore) -> StepWriter<'a> {
        StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
        }
    }
}

/// The invented files of the browser application of one version.
fn application(tag: &str) -> Vec<(String, Vec<u8>)> {
    vec![
        (
            format!("assets/index-{tag}.js"),
            format!("js {tag}").into_bytes(),
        ),
        (
            "index.html".to_owned(),
            format!("<html>{tag}</html>").into_bytes(),
        ),
        (
            format!("assets/index-{tag}.css"),
            format!("css {tag}").into_bytes(),
        ),
    ]
}

/// The version `text`.
fn version(text: &str) -> Version {
    parse_version(text).unwrap()
}

#[tokio::test]
async fn con_59_3_con_60_1_a_server_stores_its_files_then_names_them_in_one_step_of_bundles() {
    let store = FakeStore::default();
    let ports = Ports::new();
    let writer = ports.writer(&store);
    let held = store_application(&writer, &NoneCondemned, version("0.3.0"), &application("a"))
        .await
        .unwrap();
    assert_eq!(held.versions().len(), 1);
    let stored = &held.versions()[0];
    assert_eq!(stored.version, version("0.3.0"));
    assert_eq!(stored.last_seen, None);
    let files = read_files(&store, &stored.version, &stored.files)
        .await
        .unwrap();
    let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(
        paths,
        ["assets/index-a.css", "assets/index-a.js", "index.html"]
    );
    assert_eq!(read_file(&store, &files[1]).await.unwrap(), b"js a");
    let again = store_application(&writer, &NoneCondemned, version("0.3.0"), &application("a"))
        .await
        .unwrap();
    assert_eq!(again, held);
    assert_eq!(
        read_bundles(&store).await.unwrap().last().unwrap().number(),
        held.last().unwrap().number()
    );
}

#[tokio::test]
async fn con_59_1_con_59_2_sto_11_7_adm_4_4_bundles_lists_every_version_stored_in_increasing_order()
{
    let store = FakeStore::default();
    let ports = Ports::new();
    let writer = ports.writer(&store);
    store_application(
        &writer,
        &NoneCondemned,
        version("0.3.0"),
        &application("new"),
    )
    .await
    .unwrap();
    let held = store_application(
        &writer,
        &NoneCondemned,
        version("0.2.0"),
        &application("old"),
    )
    .await
    .unwrap();
    let versions: Vec<String> = held
        .versions()
        .iter()
        .map(|stored| stored.version.to_string())
        .collect();
    assert_eq!(versions, ["0.2.0", "0.3.0"]);
    let mut seen = held.versions()[0].clone();
    seen.last_seen = Instant::parse("2026-12-10T09:00:12.500Z");
    let kept = [seen.clone(), held.versions()[1].clone()];
    let written = write_bundles(&writer, &held, &kept).await.unwrap().unwrap();
    assert_eq!(written.versions()[0], seen);
    assert_eq!(read_bundles(&store).await.unwrap(), written);
    assert!(
        write_bundles(&writer, &held, &kept)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn con_59_3_a_server_that_starts_again_takes_its_version_back_without_last_seen() {
    let store = FakeStore::default();
    let ports = Ports::new();
    let writer = ports.writer(&store);
    let held = store_application(
        &writer,
        &NoneCondemned,
        version("0.2.0"),
        &application("old"),
    )
    .await
    .unwrap();
    let mut seen = held.versions()[0].clone();
    seen.last_seen = Instant::parse("2026-12-10T09:00:12.500Z");
    let kept = [seen];
    write_bundles(&writer, &held, &kept).await.unwrap().unwrap();
    let store_seen = read_bundles(&store).await.unwrap();
    let held = store_application(
        &writer,
        &NoneCondemned,
        version("0.2.0"),
        &application("old"),
    )
    .await
    .unwrap();
    assert_ne!(held, store_seen);
    assert_eq!(held.versions()[0].last_seen, None);
    assert!(write_bundles(&writer, &held, &[]).await.is_err());
    let twice = [kept[0].clone(), kept[0].clone()];
    assert!(write_bundles(&writer, &held, &twice).await.is_err());
}

#[test]
fn con_60_2_con_60_3_a_list_of_files_out_of_order_or_with_a_path_twice_is_damaged() {
    let file = |path: &str, byte: u8| StoredFile {
        path: path.to_owned(),
        content: ContentName::new([byte; 32], 0).unwrap(),
    };
    let bytes = files_bytes(version("0.3.0"), &[file("b.js", 2), file("a.js", 1)]).unwrap();
    let (read, files) = files_of(&bytes).unwrap();
    assert_eq!(read, version("0.3.0"));
    assert_eq!(files, [file("a.js", 1), file("b.js", 2)]);
    assert!(files_bytes(version("0.3.0"), &[file("a.js", 1), file("a.js", 2)]).is_err());
    assert!(files_bytes(version("0.3.0"), &[]).is_err());
    let swapped = String::from_utf8(bytes)
        .unwrap()
        .replace("\"a.js\"", "\"c.js\"");
    assert!(files_of(swapped.as_bytes()).is_err());
}

#[test]
fn con_59_2_a_version_is_major_minor_patch_without_a_leading_zero() {
    assert_eq!(parse_version("0.3.0"), Some(Version::new(0, 3, 0)));
    for text in ["0.3", "0.03.0", "0.3.0.1", "a.b.c", ""] {
        assert_eq!(parse_version(text), None, "{text}");
    }
    assert!(Version::new(0, 10, 0) > Version::new(0, 9, 1));
    let stored = StoredVersion {
        version: version("0.3.0"),
        files: ContentName::new([1; 32], 0).unwrap(),
        last_seen: None,
    };
    assert_eq!(stored.clone(), stored);
}
