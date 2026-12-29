"""A stand-in for `gh attestation verify` over invented bundles: no `gh`, no network."""
import json
import pathlib

from scripts.release import checksums, signature


def write_bundle(path, signer, bundle=None):
    """Write the invented bundle of the file at `path`, made by the workflow `signer`."""
    bundle = bundle or path.with_name(f"{path.name}.sigstore.json")
    bundle.write_text(json.dumps({"signer": signer, "subject": checksums.sha256_of(path)}),
                      encoding="utf-8")


def signer(repository, version, workflow=signature.WORKFLOW):
    """Return the identity of a workflow of `repository` for the tag of `version`."""
    return f"https://github.com/{repository}/{workflow}@refs/tags/v{version}"


def verify(command):
    """Answer as `gh attestation verify` does: refuse a bundle that is missing, that is of another
    file or that another workflow made."""
    path, bundle = command[3], pathlib.Path(command[command.index("--bundle") + 1])
    if not bundle.is_file():
        raise signature.CommandFailed(f"no bundle {bundle.name}")
    found = json.loads(bundle.read_text(encoding="utf-8"))
    if found["subject"] != checksums.sha256_of(path):
        raise signature.CommandFailed("the bundle is of another file")
    if found["signer"] != command[command.index("--cert-identity") + 1]:
        raise signature.CommandFailed("the bundle is of another workflow")
