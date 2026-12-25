"""The four platforms of a release and the names of its files (REL-1.1, DLV-2.2, DLV-3.2).

Every other script takes the name of a file from here.
"""
from typing import NamedTuple

MODULE = "ceyx"


class Platform(NamedTuple):
    """One platform: its identifier in C6 and the Rust target its program is built for."""

    identifier: str
    target: str

    @property
    def is_windows(self):
        """Whether its program ends in `.exe` and its archive is a zip."""
        return self.identifier.startswith("windows-")

    @property
    def program(self):
        """The name of the program in the archive (DLV-3.6)."""
        return f"{MODULE}.exe" if self.is_windows else MODULE


LINUX = Platform("linux-x86-64", "x86_64-unknown-linux-gnu")
PLATFORMS = (
    LINUX,
    Platform("macos-x86-64", "x86_64-apple-darwin"),
    Platform("macos-arm64", "aarch64-apple-darwin"),
    Platform("windows-x86-64", "x86_64-pc-windows-msvc"),
)
BY_IDENTIFIER = {platform.identifier: platform for platform in PLATFORMS}


def archive_name(version, platform):
    """Return the name of the archive of `platform`."""
    ending = "zip" if platform.is_windows else "tar.gz"
    return f"{MODULE}-{version}-{platform.identifier}.{ending}"


def bill_name(version, platform):
    """Return the name of the bill of materials of the archive of `platform`."""
    return f"{MODULE}-{version}-{platform.identifier}.cdx.json"


def image_name(version):
    """Return the name of the container image."""
    return f"{MODULE}-{version}-{LINUX.identifier}.oci.tar"


def sheet_name(version):
    """Return the name of the release sheet."""
    return f"{MODULE}-{version}-release.json"


def checksums_name(version):
    """Return the name of the checksums file."""
    return f"{MODULE}-{version}-sha256sums.txt"


def described_files(version):
    """Return the files the sheet lists: archives, bills of materials and image (DLV-5.4)."""
    names = [name(version, platform) for platform in PLATFORMS
             for name in (archive_name, bill_name)]
    return sorted([*names, image_name(version)])


def signed_files(version):
    """Return the files that have a bundle: every file of C6 (REL-1.1, REL-1.5)."""
    return sorted([*described_files(version), sheet_name(version), checksums_name(version)])


def other_files(version):
    """Return the files that are not of C6: the last four rows of REL-1.1."""
    return sorted([
        f"{MODULE}-{version}-contracts.tgz",
        f"{MODULE}-{version}-conformance.tgz",
        f"{MODULE}-{version}-image-components.json",
        f"{MODULE}-{version}-traceability.md",
        "ceyx.design_tokens.json",
    ])


def bundle_name(name):
    """Return the name of the Sigstore bundle of the file `name`."""
    return f"{name}.sigstore.json"
