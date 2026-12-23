//! The commands of 0.4.0 of an installer: `ceyx version`, `ceyx probe`, a backup in a folder and
//! `ceyx backup verify` (REL-4.1 to REL-4.4).

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use ceyx_configuration::Registry;

use super::backup::BACKUP_PASSES;
use super::store_cases::TestStore;
use super::{
    MemorySource, Outcome, command_arguments, folder_store, run_installation, run_with,
    store_folder, words,
};
use crate::ExitStatus;
use crate::probe::asked_address;

/// The output of a command whose arguments are refused.
const REFUSED: &str = "FAIL arguments CYX_ADM_ARGUMENTS_INVALID\nnot run\n";

/// Runs `arguments` without a configuration, a variable or a secret, none of which may be read.
fn run_alone(arguments: &[&str]) -> Outcome {
    let source = MemorySource::default();
    let outcome = run_with(
        &words(arguments),
        &Registry::installation_0_4_0(),
        None,
        &source,
    );
    assert_eq!(source.reads.get(), 0);
    outcome
}

/// A new empty folder `name` for a backup.
fn backup_folder(name: &str) -> PathBuf {
    store_folder(name)
}

/// Runs `command` on `configuration` with the option `option` of value `folder`, then `more`.
fn with_folder(
    command: &str,
    configuration: &Path,
    option: &str,
    folder: &Path,
    more: &[&str],
) -> Outcome {
    let mut options: Vec<&OsStr> = vec![option.as_ref(), folder.as_os_str()];
    options.extend(more.iter().map(OsStr::new));
    run_installation(&command_arguments(&[command], configuration, &options))
}

/// Runs `ceyx backup verify` on the folder `folder`.
fn verify(folder: &Path) -> Outcome {
    run_alone(&["backup", "verify", "--from", folder.to_str().unwrap()])
}

#[test]
fn rel_4_1_test_case_14_version_prints_one_line_and_reads_nothing() {
    let outcome = run_alone(&["version"]);
    assert_eq!(outcome.output, "ceyx 0.4.0\n");
    assert_eq!(outcome.status, ExitStatus::Passed);
    for refused in [
        &["version", "--config", "a"][..],
        &["version", "--print"],
        &["version", "0.4.0"],
        &["version", "version"],
    ] {
        let outcome = run_alone(refused);
        assert_eq!(outcome.output, REFUSED, "{refused:?}");
        assert_eq!(outcome.status, ExitStatus::CouldNotRun);
    }
}

#[test]
fn rel_4_2_a_probe_without_a_readable_configuration_failed_and_says_no_reason() {
    for arguments in [
        &["probe"][..],
        &["probe", "--config", "/there/is/no/such/file.toml"],
        &["probe", "--config", ""],
    ] {
        let outcome = run_alone(arguments);
        assert_eq!(outcome.output, "failed\n", "{arguments:?}");
        assert_eq!(outcome.status, ExitStatus::Failed);
    }
    for refused in [&["probe", "--print"][..], &["probe", "--config"]] {
        assert_eq!(run_alone(refused).output, REFUSED, "{refused:?}");
    }
}

#[test]
fn rel_4_2_a_probe_asks_the_configured_address_or_the_loopback_address_of_its_family() {
    for (listening, asked) in [
        ("0.0.0.0:8443", "127.0.0.1:8443"),
        ("[::]:8443", "[::1]:8443"),
        ("[::1]:9443", "[::1]:9443"),
        ("127.0.0.9:8443", "127.0.0.9:8443"),
        ("192.0.2.7:8443", "192.0.2.7:8443"),
        ("[2001:db8::7]:8443", "[2001:db8::7]:8443"),
    ] {
        let address = asked_address(listening.parse().unwrap());
        assert_eq!(address, asked.parse().unwrap(), "{listening}");
    }
}

#[test]
fn rel_4_3_test_case_17_backup_and_restore_take_exactly_one_of_the_folder_and_the_archive() {
    let (_, configuration) = folder_store("delivery-one-option");
    let configuration = configuration.to_str().unwrap();
    for (command, folder_option, other) in
        [("backup", "--to", "--from"), ("restore", "--from", "--to")]
    {
        let on = |more: &[&str]| {
            let mut arguments = words(&[command, "--config", configuration]);
            arguments.extend(words(more));
            run_installation(&arguments)
        };
        for refused in [
            &[][..],
            &[folder_option, "a", "--archive", "b"],
            &["--archive", "b", folder_option, "a"],
            &[folder_option],
            &[folder_option, "a", folder_option, "a"],
            &[other, "a"],
        ] {
            let outcome = on(refused);
            assert_eq!(outcome.output, REFUSED, "{command} {refused:?}");
            assert_eq!(outcome.status.code(), 2);
        }
    }
    for refused in [
        &["backup", "verify"][..],
        &["backup", "verify", "--from", "a", "--archive", "b"],
        &["backup", "verify", "--to", "a"],
        &["backup", "verify", "--config", "a", "--from", "b"],
        &["backup", "verify", "verify", "--from", "b"],
    ] {
        assert_eq!(run_alone(refused).output, REFUSED, "{refused:?}");
    }
}

#[test]
fn rel_4_3_rel_4_4_test_case_16_a_backup_in_a_folder_is_verified_and_restores_the_same_store() {
    let (folder, configuration) = folder_store("delivery-source");
    let store = TestStore::open(&folder, 0);
    store.kept();
    let destination = backup_folder("delivery-destination");
    let made = with_folder("backup", &configuration, "--to", &destination, &[]);
    assert_eq!(made.output, BACKUP_PASSES);
    let archive = destination.join("ceyx-backup.zip");
    let names: Vec<_> = std::fs::read_dir(&destination)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(names, std::slice::from_ref(&archive));
    let bytes = std::fs::read(&archive).unwrap();

    let verified = verify(&destination);
    assert_eq!(verified.output, "ok archive.read\npassed\n");
    assert_eq!(verified.status, ExitStatus::Passed);
    let by_archive = run_alone(&["backup", "verify", "--archive", archive.to_str().unwrap()]);
    assert_eq!(by_archive.output, "ok archive.read\npassed\n");

    let again = with_folder("backup", &configuration, "--to", &destination, &[]);
    assert!(
        again
            .output
            .ends_with("FAIL backup.write CYX_STO_ARCHIVE_EXISTS\nfailed\n"),
        "{}",
        again.output
    );
    assert_eq!(std::fs::read(&archive).unwrap(), bytes);

    let (_, target_configuration) = folder_store("delivery-target");
    let restored = with_folder(
        "restore",
        &target_configuration,
        "--from",
        &destination,
        &["--confirm"],
    );
    assert!(
        restored.output.ends_with("ok restore.write\npassed\n"),
        "{}",
        restored.output
    );
    let copy = backup_folder("delivery-copy");
    let made = with_folder("backup", &target_configuration, "--to", &copy, &[]);
    assert_eq!(made.output, BACKUP_PASSES);
    assert_eq!(std::fs::read(copy.join("ceyx-backup.zip")).unwrap(), bytes);
    let check = command_arguments(&["storage", "check"], &target_configuration, &[]);
    assert_eq!(run_installation(&check).status, ExitStatus::Passed);
}

#[test]
fn rel_4_3_a_backup_to_a_folder_that_does_not_exist_fails_and_makes_none() {
    let (folder, configuration) = folder_store("delivery-no-folder");
    TestStore::open(&folder, 0).kept();
    let absent = backup_folder("delivery-parent").join("absent");
    let made = with_folder("backup", &configuration, "--to", &absent, &[]);
    assert!(
        made.output
            .ends_with("FAIL backup.write CYX_STO_UNAVAILABLE\nfailed\n"),
        "{}",
        made.output
    );
    assert!(!absent.exists());
}

#[test]
fn rel_4_4_test_case_18_a_backup_that_is_changed_absent_or_no_archive_is_invalid() {
    let (folder, configuration) = folder_store("delivery-damaged");
    TestStore::open(&folder, 0).kept();
    let destination = backup_folder("delivery-damaged-backup");
    with_folder("backup", &configuration, "--to", &destination, &[]);
    let archive = destination.join("ceyx-backup.zip");
    let bytes = std::fs::read(&archive).unwrap();
    let invalid = "FAIL archive.read CYX_STO_ARCHIVE_INVALID";
    for position in 0..bytes.len() {
        let mut changed = bytes.clone();
        changed[position] ^= 1;
        std::fs::write(&archive, &changed).unwrap();
        let outcome = verify(&destination);
        assert!(
            outcome.output.starts_with(invalid) && outcome.output.ends_with("\nfailed\n"),
            "{position}: {}",
            outcome.output
        );
        assert_eq!(outcome.status, ExitStatus::Failed);
        assert_eq!(std::fs::read(&archive).unwrap(), changed);
    }
    for content in [&b""[..], b"not a ZIP file", &bytes[..bytes.len() / 2]] {
        std::fs::write(&archive, content).unwrap();
        assert_eq!(verify(&destination).output, format!("{invalid}\nfailed\n"));
    }
    std::fs::remove_file(&archive).unwrap();
    for absent in [destination.clone(), destination.join("absent")] {
        let outcome = verify(&absent);
        assert_eq!(outcome.output, format!("{invalid}\nfailed\n"));
        assert_eq!(outcome.status.code(), 1);
    }
}
