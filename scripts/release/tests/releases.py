"""An invented release for the tests: a folder with every file of REL-1.1 but the sheet, the
checksums and the bundles, with an image whose manifest its index names."""
import hashlib
import io
import json
import pathlib
import tarfile

from scripts.release import platforms

VERSION = "0.4.0"


def tar(entries):
    """Return a tar of the entries, each a file `(name, content)`, one with extended records
    `(name, content, records)` or a link `(name, target, type)`."""
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w") as archive:
        for name, content, *kind in entries:
            member = tarfile.TarInfo(name)
            if kind and isinstance(kind[0], dict):
                member.pax_headers = kind.pop()
            if kind:
                member.type, member.linkname = kind[0], content
                archive.addfile(member)
            else:
                member.size = len(content)
                archive.addfile(member, io.BytesIO(content))
    return raw.getvalue()


def manifest(layer):
    """Return the manifest of an image of one layer."""
    digest = f"sha256:{hashlib.sha256(layer).hexdigest()}"
    return json.dumps({"schemaVersion": 2, "layers": [{"digest": digest}]}).encode("utf-8")


def image(links=(), manifests=1, changed=False):
    """Return an OCI image layout archive with one layer, which holds the entries `links`.

    Its index names its manifest `manifests` times; when `changed`, the manifest is another one.
    """
    layer = tar([("ceyx", b"program"), *links])
    written = manifest(layer)
    entry = {"mediaType": "application/vnd.oci.image.manifest.v1+json",
             "digest": f"sha256:{hashlib.sha256(written).hexdigest()}"}
    index = json.dumps({"schemaVersion": 2, "manifests": [entry] * manifests}).encode("utf-8")
    return tar([
        ("oci-layout", b"{}"), ("index.json", index),
        (f"blobs/sha256/{hashlib.sha256(layer).hexdigest()}", layer),
        (f"blobs/sha256/{entry['digest'].removeprefix('sha256:')}", written + b" " * changed),
    ])


MANIFEST = manifest(tar([("ceyx", b"program")]))
IMAGE_DIGEST = f"sha256:{hashlib.sha256(MANIFEST).hexdigest()}"


def write(folder):
    """Write the files of the invented release to `folder`."""
    names = platforms.described_files(VERSION) + platforms.other_files(VERSION)
    for name in names:
        (pathlib.Path(folder) / name).write_bytes(f"invented {name}\n".encode("utf-8"))
    (pathlib.Path(folder) / platforms.image_name(VERSION)).write_bytes(image())
