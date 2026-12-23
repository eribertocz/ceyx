"""The manifest of the container image inside its OCI image layout archive (REL-1.6)."""
import hashlib
import json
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


def manifest_digest(path):
    """Return the digest of the manifest of the one image in the archive at `path`.

    Raises ImageRefused unless the index names one image manifest and its bytes have that digest.
    """
    with tarfile.open(path) as archive:
        member(archive, "oci-layout")
        entries = json.loads(member(archive, INDEX))["manifests"]
        if len(entries) != 1 or entries[0]["mediaType"] != MANIFEST:
            raise ImageRefused("REL-1.6: the archive does not hold exactly one image")
        digest = entries[0]["digest"]
        algorithm, _, value = digest.partition(":")
        content = member(archive, f"blobs/{algorithm}/{value}")
    if digest != f"sha256:{hashlib.sha256(content).hexdigest()}":
        raise ImageRefused(f"REL-1.6: the manifest of the image is not {digest}")
    return digest
