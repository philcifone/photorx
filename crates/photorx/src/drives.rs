//! The drives connected to this computer, for the folder picker: network
//! shares, USB disks and other disks of their own. The computer connects
//! them; photoRx only sees that they are there.
//!
//! On Linux they come from the kernel's list of mounts, which is read
//! without touching the drives, so one that does not answer holds up
//! nothing. The system's own folders are never among them.

use std::path::{Path, PathBuf};

/// File systems of real disks, and of shares on other computers. Everything
/// else that is mounted is the system's own (proc, tmpfs, overlay...).
#[cfg(any(target_os = "linux", test))]
const KINDS: &[&str] = &[
    "ext2",
    "ext3",
    "ext4",
    "xfs",
    "btrfs",
    "zfs",
    "f2fs",
    "bcachefs",
    "jfs",
    "vfat",
    "exfat",
    "ntfs",
    "ntfs3",
    "fuseblk",
    "hfsplus",
    "apfs",
    "nfs",
    "nfs4",
    "cifs",
    "smb3",
    "9p",
    "virtiofs",
    "ceph",
    "glusterfs",
    "afs",
    "davfs",
];
/// Of the programs that make a file system themselves (sshfs, rclone,
/// mergerfs...), those that are not drives.
#[cfg(any(target_os = "linux", test))]
const NOT_DRIVES: &[&str] = &[
    "fuse.portal",
    "fuse.gvfsd-fuse",
    "fuse.snapfuse",
    "fuse.lxcfs",
];
/// The system's folders. A drive mounted here is part of it.
#[cfg(any(target_os = "linux", test))]
const SYSTEM: &[&str] = &[
    "/bin", "/boot", "/dev", "/efi", "/etc", "/home", "/lib", "/lib64", "/nix", "/opt", "/proc",
    "/root", "/run", "/sbin", "/snap", "/sys", "/tmp", "/usr", "/var",
];
/// Where desktops connect USB disks, inside one of those.
#[cfg(any(target_os = "linux", test))]
const USB: &str = "/run/media";

/// The drives, by path. Without those in the home folder, which the picker
/// opens anyway, or that are photoRx's data folder.
#[cfg(target_os = "linux")]
pub fn connected(home: Option<&Path>, data: &Path) -> Vec<PathBuf> {
    let mounts = std::fs::read("/proc/self/mountinfo").unwrap_or_default();
    in_mounts(&mounts, home, data)
}

/// A Mac connects every drive under /Volumes; its own disk is a link there.
#[cfg(not(target_os = "linux"))]
pub fn connected(_home: Option<&Path>, _data: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir("/Volumes")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

/// Without the camera cards among them (`cards`: where those are mounted).
/// Import has them, and photoRx only ever reads a card, so it is no place
/// for exports. A USB stick without a camera's DCIM folder is not a card.
pub fn less_cards(mut drives: Vec<PathBuf>, cards: &[PathBuf]) -> Vec<PathBuf> {
    drives.retain(|d| !cards.contains(d));
    drives
}

/// The drives in `/proc/self/mountinfo`'s text. One mounted inside another
/// is reached through that one, and is not listed itself.
#[cfg(any(target_os = "linux", test))]
fn in_mounts(mounts: &[u8], home: Option<&Path>, data: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = mounts
        .split(|b| *b == b'\n')
        .filter_map(|line| {
            let mut words = line.split(|b| *b == b' ');
            // ID, parent, device, root, then where it is mounted.
            let at = plain(words.nth(4)?);
            // Some optional words, a dash, then the kind.
            let kind = words.skip_while(|w| *w != b"-").nth(1)?;
            let kind = std::str::from_utf8(kind).ok()?;
            let drive =
                KINDS.contains(&kind) || (kind.starts_with("fuse.") && !NOT_DRIVES.contains(&kind));
            let system = at.parent().is_none()
                || (SYSTEM.iter().any(|s| at.starts_with(s)) && !at.starts_with(USB));
            let own = home.is_some_and(|h| at.starts_with(h)) || at.starts_with(data);
            (drive && !system && !own).then_some(at)
        })
        .collect();
    found.sort();
    let mut out: Vec<PathBuf> = Vec::new();
    for f in found {
        if !out.iter().any(|o| f.starts_with(o)) {
            out.push(f);
        }
    }
    out
}

/// The kernel writes a space in a path as `\040`, and so on.
#[cfg(any(target_os = "linux", test))]
fn plain(word: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    let mut out = Vec::with_capacity(word.len());
    let mut i = 0;
    while i < word.len() {
        let code = (word[i] == b'\\')
            .then(|| word.get(i + 1..i + 4))
            .flatten()
            .and_then(|d| std::str::from_utf8(d).ok())
            .and_then(|d| u8::from_str_radix(d, 8).ok());
        out.push(code.unwrap_or(word[i]));
        i += if code.is_some() { 4 } else { 1 };
    }
    std::ffi::OsString::from_vec(out).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_and_disks_but_nothing_of_the_systems() {
        let mounts = br"21 1 8:2 / / rw,relatime shared:1 - ext4 /dev/sda2 rw
22 21 0:5 / /proc rw - proc proc rw
23 21 8:1 / /boot/efi rw shared:3 - vfat /dev/sda1 rw
24 21 8:3 / /home rw - ext4 /dev/sda3 rw
25 24 0:60 / /home/me/nas rw - fuse.sshfs me@nas: rw
26 21 0:50 / /mnt/nas rw shared:9 master:2 - nfs4 10.0.0.2:/tank rw
27 26 0:51 / /mnt/nas/photos rw - nfs4 10.0.0.2:/tank/photos rw
28 21 8:17 / /run/media/me/My\040Disk rw - exfat /dev/sdb1 rw
29 21 0:61 / /run/user/1000/doc rw - fuse.portal portal rw
30 21 0:44 / /tank rw - zfs tank rw
31 21 0:45 / /var/lib/docker/overlay2/x rw - overlay overlay rw
32 21 0:46 / /srv/data/photorx rw - ext4 /dev/sdc1 rw
33 21 0:47 / /mnt/nas2 rw - cifs //nas/b rw
";
        let found = in_mounts(
            mounts,
            Some(Path::new("/home/me")),
            Path::new("/srv/data/photorx"),
        );
        let want = ["/mnt/nas", "/mnt/nas2", "/run/media/me/My Disk", "/tank"];
        assert_eq!(found, want.map(PathBuf::from));
        let left = less_cards(found, &["/run/media/me/My Disk".into()]);
        assert_eq!(left, ["/mnt/nas", "/mnt/nas2", "/tank"].map(PathBuf::from));
    }
}
