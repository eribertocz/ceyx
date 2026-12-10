//! The start of the local folder: the trial, the lock and the temporary names (STO-4.3,
//! STO-4.9, STO-4.10, STO-4.16).

use super::{TestFolder, code_and_wait, name, open, randomness};
use crate::store::{CreateOutcome, FolderUse, LocalFolder, ObjectStore};

/// The temporary name of `last_segment`, with fixed hexadecimal characters.
fn temporary(last_segment: &str) -> String {
    format!(".{last_segment}.0123456789abcdef0123456789abcdef.tmp")
}

/// Writes the files of a stop between the steps of a create: `c` without its final name, and
/// `d` beside its final name, at the root and in `a/`.
fn write_leftovers(folder: &TestFolder) {
    for directory in [folder.path().to_owned(), folder.path().join("a")] {
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join(temporary("c")), [7]).unwrap();
        std::fs::write(directory.join(temporary("d")), [8]).unwrap();
        std::fs::write(directory.join("d"), [8]).unwrap();
    }
}

#[test]
fn sto_4_3_sto_4_16_a_second_server_on_a_folder_is_refused() {
    let folder = TestFolder::new(9);
    let _first = open(folder.path(), FolderUse::Server);
    let failure = LocalFolder::open(folder.path(), randomness(), FolderUse::Server)
        .err()
        .unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_FOLDER_IN_USE", Some(60)));
}

#[test]
fn sto_4_3_the_lock_is_released_when_the_server_folder_is_dropped() {
    let folder = TestFolder::new(21);
    drop(open(folder.path(), FolderUse::Server));
    let _second = open(folder.path(), FolderUse::Server);
}

#[tokio::test]
async fn sto_4_3_a_command_works_beside_a_server() {
    let folder = TestFolder::new(10);
    let _server = open(folder.path(), FolderUse::Server);
    let command = open(folder.path(), FolderUse::Command);
    let created = command.create(&name("a"), vec![1]).await.unwrap();
    assert_eq!(created, CreateOutcome::Created);
}

#[test]
fn sto_4_9_a_server_removes_the_temporary_names_left_by_a_stop() {
    let folder = TestFolder::new(11);
    write_leftovers(&folder);
    let _server = open(folder.path(), FolderUse::Server);
    assert_eq!(folder.files(), [".ceyx-lock", "a/d", "d"]);
    assert_eq!(std::fs::read(folder.path().join("d")).unwrap(), [8]);
}

#[test]
fn sto_4_9_a_command_removes_no_temporary_name() {
    let folder = TestFolder::new(12);
    write_leftovers(&folder);
    let before = folder.files();
    let _command = open(folder.path(), FolderUse::Command);
    assert_eq!(folder.files(), before);
}

#[test]
fn sto_4_9_only_the_form_of_a_temporary_name_is_removed() {
    let folder = TestFolder::new(22);
    let kept = [
        ".c.0123456789abcdef0123456789abcde.tmp",
        ".c.0123456789ABCDEF0123456789abcdef.tmp",
        "..0123456789abcdef0123456789abcdef.tmp",
        ".Q.0123456789abcdef0123456789abcdef.tmp",
        ".c.0123456789abcdef0123456789abcdef.tmpx",
        "c.0123456789abcdef0123456789abcdef.tmp",
    ];
    for file in kept {
        std::fs::write(folder.path().join(file), [0]).unwrap();
    }
    std::fs::write(folder.path().join(temporary("x.y-z_1")), [0]).unwrap();
    let _server = open(folder.path(), FolderUse::Server);
    let mut expected: Vec<&str> = kept.iter().copied().chain([".ceyx-lock"]).collect();
    expected.sort_unstable();
    assert_eq!(folder.files(), expected);
}

#[test]
fn sto_4_10_a_missing_path_or_a_file_is_unsupported() {
    let folder = TestFolder::new(16);
    let file = folder.path().join("file");
    std::fs::write(&file, [0]).unwrap();
    for path in [folder.path().join("missing"), file] {
        let failure = LocalFolder::open(&path, randomness(), FolderUse::Command)
            .err()
            .unwrap();
        assert_eq!(
            code_and_wait(&failure),
            ("CYX_STO_FOLDER_UNSUPPORTED", Some(60))
        );
    }
}

#[test]
fn sto_4_10_the_trial_leaves_no_file() {
    let folder = TestFolder::new(20);
    drop(open(folder.path(), FolderUse::Server));
    assert_eq!(folder.files(), [".ceyx-lock"]);
    drop(open(folder.path(), FolderUse::Command));
    assert_eq!(folder.files(), [".ceyx-lock"]);
}
