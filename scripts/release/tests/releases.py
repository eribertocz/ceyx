"""An invented release for the tests: a folder with every file of REL-1.1 but the sheet, the
checksums and the bundles, with an image whose manifest its index names."""
import hashlib
import io
import json
import pathlib
import tarfile

from scripts.release import platforms

VERSION = "0.4.0"


def image(manifests=1, manifest=b'{"schemaVersion":2}'):
    """Return an OCI image layout archive whose index names one manifest `manifests` times."""
    digest = hashlib.sha256(b'{"schemaVersion":2}').hexdigest()
    entry = {"mediaType": "application/vnd.oci.image.manifest.v1+json", "digest": f"sha256:{digest}"}
    index = json.dumps({"schemaVersion": 2, "manifests": [entry] * manifests}).encode("utf-8")
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w") as archive:
        for name, content in (("oci-layout", b"{}"), ("index.json", index),
                              (f"blobs/sha256/{digest}", manifest)):
            member = tarfile.TarInfo(name)
            member.size = len(content)
            archive.addfile(member, io.BytesIO(content))
    return raw.getvalue()


def write(folder):
    """Write the files of the invented release to `folder`."""
    names = platforms.described_files(VERSION) + platforms.other_files(VERSION)
    for name in names:
        (pathlib.Path(folder) / name).write_bytes(f"invented {name}\n".encode("utf-8"))
    (pathlib.Path(folder) / platforms.image_name(VERSION)).write_bytes(image())
