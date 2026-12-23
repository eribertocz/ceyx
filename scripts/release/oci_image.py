"""The container image inside its OCI image layout archive (REL-1.6): the digest of its manifest,
and that no layer holds a link that leaves the image, which C6 refuses (DLV-3.5)."""
import hashlib
import io
import json
import posixpath
import tarfile

INDEX = "index.json"
MANIFEST = "application/vnd.oci.image.manifest.v1+json"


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
    """Raise ImageRefused, naming it, for a link of a layer that leaves the image."""
    for layer in manifest["layers"]:
        with tarfile.open(fileobj=io.BytesIO(blob(archive, layer["digest"]))) as content:
            for entry in content:
                if leaves(entry):
                    raise ImageRefused(f"REL-1.6: the image holds the link {entry.name} to "
                                       f"{entry.linkname}, outside it")


def manifest_digest(path):
    """Return the digest of the manifest of the one image in the archive at `path`.

    Raises ImageRefused unless the index names one image manifest, every blob read has its digest
    and no link of a layer leaves the image.
    """
    with tarfile.open(path) as archive:
        member(archive, "oci-layout")
        entries = json.loads(member(archive, INDEX))["manifests"]
        if len(entries) != 1 or entries[0]["mediaType"] != MANIFEST:
            raise ImageRefused("REL-1.6: the archive does not hold exactly one image")
        digest = entries[0]["digest"]
        check_layers(archive, json.loads(blob(archive, digest)))
    return digest
