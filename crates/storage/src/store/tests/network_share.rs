//! The network share check of the folder (STO-4.10): pure functions, on every platform.

use crate::store::network_share::{is_network_type, is_unc_path, mountinfo_refuses};

/// A mount table with `/` as `ext4` and `/srv/share` as `nfs4`.
const MOUNTINFO: &str = "\
22 1 8:1 / / rw,relatime shared:1 - ext4 /dev/sda1 rw
40 22 0:45 / /srv/share rw,relatime shared:20 - nfs4 server:/export rw,vers=4.2
41 22 0:46 / /media/my\\040disk rw,relatime - cifs //server/disk rw
";

#[test]
fn sto_4_10_a_path_under_a_network_mount_is_refused() {
    assert!(mountinfo_refuses(MOUNTINFO, "/srv/share/ceyx"));
    assert!(mountinfo_refuses(MOUNTINFO, "/srv/share"));
    assert!(mountinfo_refuses(MOUNTINFO, "/media/my disk/ceyx"));
}

#[test]
fn sto_4_10_a_mount_is_matched_by_whole_segments() {
    assert!(!mountinfo_refuses(MOUNTINFO, "/srv/shared"));
    assert!(!mountinfo_refuses(MOUNTINFO, "/srv"));
    assert!(!mountinfo_refuses(MOUNTINFO, "/home/ceyx"));
}

#[test]
fn sto_4_10_the_last_mount_on_a_mount_point_wins() {
    let text = format!("{MOUNTINFO}50 40 0:50 / /srv/share rw - ext4 /dev/sdb1 rw\n");
    assert!(!mountinfo_refuses(&text, "/srv/share/ceyx"));
}

#[test]
fn sto_4_10_the_eleven_network_types_are_refused() {
    for mount_type in [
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
    ] {
        assert!(is_network_type(mount_type), "{mount_type}");
    }
}

#[test]
fn sto_4_10_local_types_are_accepted() {
    for mount_type in ["ext4", "xfs", "btrfs", "tmpfs", "zfs"] {
        assert!(!is_network_type(mount_type), "{mount_type}");
    }
}

#[test]
fn sto_4_10_a_unc_path_is_refused_on_windows() {
    assert!(is_unc_path(r"\\?\UNC\server\share\ceyx"));
    assert!(!is_unc_path(r"\\?\C:\ceyx"));
}
