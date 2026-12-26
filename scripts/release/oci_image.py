"""The container image inside its OCI image layout archive (REL-1.6): the digest of its manifest,
and that no layer holds what C6 refuses: a link that leaves the image (DLV-3.5), or an extended
record outside its list (DLV-3.9), such as the notes a storage driver writes of its own disk."""
import hashlib
import io
import json
import posixpath
import tarfile

INDEX = "index.json"
MANIFEST = "application/vnd.oci.image.manifest.v1+json"
# DLV-3.9, item 4, as `ornis` 0.2.2 has it: the records an entry may have.
RECORDS = {"path", "linkpath", "size", "uid", "gid", "uname", "gname", "mtime", "atime", "ctime",
           "SCHILY.dev", "SCHILY.ino", "SCHILY.nlink", "SCHILY.fflags", "LIBARCHIVE.creationtime",
           "SCHILY.xattr.security.capability"}


class ImageRefused(ValueError):
    """The archive does not hold exactly one image whose manifest its index names."""


def member(archive, name):
    """Return the bytes of the file `name` of an open archive."""
    try:
        found = archive.extractfile(name)
    except KeyError:
        found = None
    if found is None:
        raise ImageRefused(f"REL-1.6: the image has no {name}")
    return found.read()


def blob(archive, digest):
    """Return the bytes of the blob `digest`; raise ImageRefused when they have another digest."""
    algorithm, _, value = digest.partition(":")
    content = member(archive, f"blobs/{algorithm}/{value}")
    if digest != f"sha256:{hashlib.sha256(content).hexdigest()}":
        raise ImageRefused(f"REL-1.6: a blob of the image is not {digest}")
    return content


def leaves(entry):
    """Return whether an entry of a layer is a link whose target is outside the image."""
    if not (entry.issym() or entry.islnk()):
        return False
    folder = posixpath.dirname(entry.name) if entry.issym() else ""
    target = posixpath.normpath(posixpath.join(folder, entry.linkname))
    return target.startswith("/") or target.split("/")[0] == ".."


def check_layers(archive, manifest):
    """Raise ImageRefused, naming it, for a link of a layer that leaves the image, and for an
    extended record that is not one of `RECORDS`."""
    for layer in manifest["layers"]:
        with tarfile.open(fileobj=io.BytesIO(blob(archive, layer["digest"]))) as content:
            for entry in content:
                if leaves(entry):
                    raise ImageRefused(f"REL-1.6: the image holds the link {entry.name} to "
                                       f"{entry.linkname}, outside it")
                for record in sorted(set(entry.pax_headers) - RECORDS):
                    raise ImageRefused(f"REL-1.6: the image holds the record {record} of "
                                       f"{entry.name}, which DLV-3.9 does not allow")


def manifest_digest(path):
    """Return the digest of the manifest of the one image in the archive at `path`.

    Raises ImageRefused unless the index names one image manifest, every blob read has its digest
    and its layers hold nothing C6 refuses.
    """
    with tarfile.open(path) as archive:
        member(archive, "oci-layout")
        entries = json.loads(member(archive, INDEX))["manifests"]
        if len(entries) != 1 or entries[0]["mediaType"] != MANIFEST:
            raise ImageRefused("REL-1.6: the archive does not hold exactly one image")
        digest = entries[0]["digest"]
        check_layers(archive, json.loads(blob(archive, digest)))
    return digest
