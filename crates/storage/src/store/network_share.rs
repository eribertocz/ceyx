//! The network share check of a local folder (STO-4.10): the decision is pure, the reading of
//! the platform is one function.

use std::path::Path;

use ceyx_contracts::error::Failure;

use super::failures::folder_unsupported;

/// The mount types of Linux that are network shares.
const NETWORK_TYPES: [&str; 11] = [
    "nfs",
    "nfs4",
    "cifs",
    "smb3",
    "smbfs",
    "9p",
    "afs",
    "ceph",
    "glusterfs",
    "lustre",
    "fuse.sshfs",
];

/// The mount table of the process, on Linux.
const MOUNTINFO_PATH: &str = "/proc/self/mountinfo";

/// The start of a canonical UNC path, on Windows.
const UNC_PREFIX: &str = r"\\?\UNC\";

/// The separator of the optional fields from the mount type in a line of the mount table.
const TYPE_SEPARATOR: &str = " - ";

/// The position of the mount point among the fields of a line of the mount table.
const MOUNT_POINT_FIELD: usize = 4;

/// Refuses the folder at the canonical path `canonical` when it is on a network share: on
/// Linux by its mount type, on Windows by its UNC path; macOS gives no answer.
///
/// # Errors
///
/// `CYX_STO_FOLDER_UNSUPPORTED` on a network share, or when the mount table of Linux cannot be
/// read.
pub(super) fn refuse_network_share(canonical: &Path) -> Result<(), Failure> {
    let path = canonical.to_string_lossy();
    let refused = if cfg!(target_os = "linux") {
        let mountinfo = std::fs::read(MOUNTINFO_PATH).map_err(|_| folder_unsupported())?;
        mountinfo_refuses(&String::from_utf8_lossy(&mountinfo), &path)
    } else if cfg!(windows) {
        is_unc_path(&path)
    } else {
        false
    };
    if refused {
        Err(folder_unsupported())
    } else {
        Ok(())
    }
}

/// Whether `mount_type` is a network share.
pub(super) fn is_network_type(mount_type: &str) -> bool {
    NETWORK_TYPES.contains(&mount_type)
}

/// Whether `path` is a canonical UNC path of Windows.
pub(super) fn is_unc_path(path: &str) -> bool {
    path.starts_with(UNC_PREFIX)
}

/// Whether the mount table `mountinfo` puts `path` on a network share: the mount whose mount
/// point is the longest prefix of `path` by whole segments holds it; of two on one mount
/// point, the later line, which is mounted over the earlier.
pub(super) fn mountinfo_refuses(mountinfo: &str, path: &str) -> bool {
    let mut holder: Option<(usize, &str)> = None;
    for (mount_point, mount_type) in mountinfo.lines().filter_map(mount_of_line) {
        let longer = holder.is_none_or(|(length, _)| mount_point.len() >= length);
        if longer && holds(&mount_point, path) {
            holder = Some((mount_point.len(), mount_type));
        }
    }
    holder.is_some_and(|(_, mount_type)| is_network_type(mount_type))
}

/// The mount point, unescaped, and the mount type of one line of the mount table.
fn mount_of_line(line: &str) -> Option<(String, &str)> {
    let (fields, after) = line.split_once(TYPE_SEPARATOR)?;
    let mount_point = fields.split(' ').nth(MOUNT_POINT_FIELD)?;
    let mount_type = after.split(' ').next()?;
    Some((unescape(mount_point), mount_type))
}

/// Whether the mount point `mount_point` holds `path`, by whole segments.
fn holds(mount_point: &str, path: &str) -> bool {
    mount_point == "/"
        || path
            .strip_prefix(mount_point)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// `field` with its octal escapes (`\040` for a space) replaced by their byte.
fn unescape(field: &str) -> String {
    let bytes = field.as_bytes();
    let mut unescaped = Vec::with_capacity(bytes.len());
    let mut position = 0;
    while let Some(&byte) = bytes.get(position) {
        if let Some(escaped) = bytes.get(position..position + 4).and_then(octal_escape) {
            unescaped.push(escaped);
            position += 4;
        } else {
            unescaped.push(byte);
            position += 1;
        }
    }
    String::from_utf8_lossy(&unescaped).into_owned()
}

/// The byte of `group` when it is `\` and three octal digits.
fn octal_escape(group: &[u8]) -> Option<u8> {
    let [b'\\', digits @ ..] = group else {
        return None;
    };
    digits.iter().try_fold(0_u8, |value, digit| {
        let digit = digit.checked_sub(b'0').filter(|digit| *digit < 8)?;
        value.checked_mul(8)?.checked_add(digit)
    })
}
