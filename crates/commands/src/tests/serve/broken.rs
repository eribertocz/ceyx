//! `ceyx serve` whose output breaks after a number of lines: it stops at the line that cannot
//! be written, with exit code 2, and tries nothing more (ADM-7.6, ADM-7.13).

use std::io;

use ceyx_storage::store::{FolderUse, LocalFolder};

use super::super::brand_files::logo_png;
use super::super::{randomness, store_folder};
use super::brand::{binary_file, brand_table};
use super::{Door, configuration, secrets, serve, serve_to};
use crate::ExitStatus;

/// A writer that takes `lines` lines, then fails every write.
struct BrokenAfter {
    /// The lines it still takes.
    lines: usize,
}

impl io::Write for BrokenAfter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        if self.lines == 0 {
            return Err(io::Error::other("broken"));
        }
        self.lines -= (buffer.split(|byte| *byte == b'\n').count() - 1).min(self.lines);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.lines == 0 {
            return Err(io::Error::other("broken"));
        }
        Ok(())
    }
}

/// Runs `serve` on the configuration `name` with the lines `more`, its output breaking after
/// each count of lines short of its whole output, and checks that every run could not run.
fn breaks_at_every_line(name: &str, more: &str, prepare: impl Fn(&std::path::Path)) {
    let folder = store_folder(name);
    prepare(&folder);
    let path = configuration(name, &folder, more);
    let (whole, _) = serve(&path, &secrets(), Some(&Door::default()));
    for lines in 0..whole.lines().count() {
        let folder = store_folder(name);
        prepare(&folder);
        let path = configuration(name, &folder, more);
        let mut output = BrokenAfter { lines };
        let status = serve_to(&path, &secrets(), Some(&Door::default()), &mut output);
        assert_eq!(status, ExitStatus::CouldNotRun, "after {lines} lines");
        assert_eq!(status.code(), 2);
    }
}

#[test]
fn adm_7_13_adm_7_6_a_broken_output_stops_a_start_with_a_brand_at_its_line() {
    let logo = binary_file("serve-broken-logo.png", &logo_png());
    breaks_at_every_line("serve-broken-brand", &brand_table(&[&logo], &[]), |_| {});
}

#[test]
fn adm_7_13_adm_7_6_a_broken_output_stops_a_failed_start_at_its_line() {
    let logo = binary_file("serve-broken-failed-logo.png", &logo_png());
    breaks_at_every_line(
        "serve-broken-failed",
        &brand_table(&[&logo], &[]),
        |folder| {
            std::mem::forget(LocalFolder::open(folder, randomness(), FolderUse::Server).unwrap());
        },
    );
}

#[test]
fn adm_7_13_adm_7_6_a_broken_output_stops_a_failed_brand_store_at_its_line() {
    let logo = binary_file("serve-broken-store-logo.png", &logo_png());
    breaks_at_every_line(
        "serve-broken-store",
        &brand_table(&[&logo], &[]),
        |folder| std::fs::write(folder.join("resources"), b"not a folder").unwrap(),
    );
}
