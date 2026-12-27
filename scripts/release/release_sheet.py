#!/usr/bin/env python3
"""The release sheet (REL-2.1 to REL-2.3, REL-2.5): `ceyx-<version>-release.json`.

It is written from the files of the release, the contracts of the repository, the release notes
and the constants of REL-2.2 and REL-2.3, and is valid against `release-sheet-1.schema.json`, the
copy of the schema of `ornis` at the version `ornis_delivery.toml` pins. The same files give the
same bytes. The version of a contract is the highest its published examples carry.

With `--rehearsal`, for a pull request, the release notes may not be written yet.

Usage: python3 scripts/release/release_sheet.py --version <X.Y.Z> --commit <commit>
       --folder <files of the release> [--rehearsal]
"""
import argparse
import json
import pathlib
import sys

import jsonschema

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import advisories  # noqa: E402  (after the path of this folder)
import checksums  # noqa: E402
import oci_image  # noqa: E402
import platforms  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
SCHEMA = pathlib.Path(__file__).resolve().parent / "release-sheet-1.schema.json"
REPOSITORY = f"https://github.com/{advisories.REPOSITORY}"
RELEASE_WORKFLOW = ".github/workflows/release.yml"
COMMANDS = {
    "start": "serve --config {configuration}",
    "check_configuration": "check --config {configuration}",
    "version": "version",
    "probe": "probe --config {configuration}",
    "backup": "backup --config {configuration} --to {destination}",
    "restore": "restore --config {configuration} --from {source} --confirm",
    "verify_backup": "backup verify --from {source}",
}
BINDINGS = {
    "listen_address": "server.listen_address",
    "listen_port": "server.listen_port",
    "public_url": "server.address",
    "tls_certificate": "server.tls_certificate",
    "tls_key": "server.tls_key",
    "tls_reload": "restart",
    "tls_trust_bundle": "server.trusted_authorities",
    "issuers": "identity.issuers",
    "issuer_keys": {
        "client_id": "client_id",
        "client_secret": "client_secret",
        "groups_claim": "groups_claim",
        "scope_ceiling": None,
    },
    "role_mapping": {"key": "roles.mapping", "roles": ["administrator", "author", "reader"]},
    "generated_secrets": [
        {"key": "keys.sessions", "bytes": 32},
        {"key": "keys.signing", "bytes": 32},
    ],
    "peers": {"accipiter": "accipiter.address"},
    "language": "language.default",
    "secret_reference": "file_table",
}
EXIT_CODES = ("Every step passed", "A check or a step failed", "The command could not run")
STATE = {
    "name": "store",
    "role": "durable",
    "configuration_key": "storage.folder",
    "places": ["directory"],
}
ISSUER_KEYS = ("issuer", "client_id", "client_secret", "client_key", "algorithms", "logout_hint",
               "groups_claim", "groups_from")
# The keys of the previous minor version that each version renames or removes (REL-3.9).
CONFIGURATION_CHANGES = {
    "0.4.0": [
        {"key": "server.listen", "change": "removed", "replacement": "server.listen_address"},
        {"key": "server.listen", "change": "removed", "replacement": "server.listen_port"},
        *({"key": f"identity.{key}", "change": "renamed", "replacement": f"identity.issuers.{key}"}
          for key in ISSUER_KEYS),
    ],
}
ACCEPTS = {"module": "accipiter", "versions": ">=0.2.0, <1.0.0", "contracts": []}


def described_file(folder, name):
    """Return the entry of one file of the release."""
    path = pathlib.Path(folder) / name
    platform = next(platform for platform in platforms.PLATFORMS
                    if f"-{platform.identifier}." in name)
    role = {".json": "bill_of_materials", ".tar": "image"}.get(path.suffix, "archive")
    entry = {"name": name, "role": role, "platform": platform.identifier,
             "sha256": checksums.sha256_of(path), "size": path.stat().st_size}
    if role == "image":
        entry |= {"image_digest": oci_image.manifest_digest(path),
                  "program_path": "/ceyx", "user": "65532:65532"}
    return entry


def contracts(root):
    """Return the name and version of every contract of the repository at `root`, by name.

    Raises ValueError for a contract none of whose examples carries its version.
    """
    found = []
    for schema in sorted((root / "contracts" / "schemas").glob("*.schema.json")):
        properties = json.loads(schema.read_text(encoding="utf-8")).get("properties", {})
        if "contract_version" not in properties:
            continue
        name = properties["contract"]["const"]
        examples = (root / "contracts" / "examples" / name).glob("*.json")
        documents = [json.loads(path.read_text(encoding="utf-8")) for path in examples]
        versions = [document["contract_version"] for document in documents
                    if document.get("contract") == name]
        if not versions:
            raise ValueError(f"REL-2.2: no example gives the version of {name}")
        highest = max(versions, key=lambda version: [int(part) for part in version.split(".")])
        found.append({"name": name, "version": highest})
    return found


def configuration(version):
    """Return the member `configuration` of the sheet."""
    return {
        "format": "toml",
        "reference": f"{REPOSITORY}/blob/v{version}/spec/behavior/configuration.md",
        "schema": "ceyx.config.schema.json",
        "bindings": BINDINGS,
    }


def upgrade(version):
    """Return the member `upgrade` of the sheet."""
    return {
        "reads_state_from": f">=0.1.0, <={version}",
        "migration": "automatic",
        "downgrade": "restore_only",
        "configuration_changes": CONFIGURATION_CHANGES.get(version, []),
    }


def sheet(version, commit, folder, provides, fixes):
    """Return the release sheet of the files of `folder`."""
    return {
        "delivery_contract": "1.1",
        "module": platforms.MODULE,
        "version": version,
        "kind": "service",
        "source": {"repository": REPOSITORY, "tag": f"v{version}", "commit": commit,
                   "release_workflow": RELEASE_WORKFLOW},
        "platforms": [platform.identifier for platform in platforms.PLATFORMS],
        "files": [described_file(folder, name) for name in platforms.described_files(version)],
        "programs": [{"name": platforms.MODULE, "role": "main"}],
        "commands": {name: line.split() for name, line in COMMANDS.items()},
        "configuration": configuration(version),
        "stop_seconds": 60,
        "exit_codes": [{"code": code, "meaning": text} for code, text in enumerate(EXIT_CODES)],
        "state": [STATE],
        "backup": {"method": "commands", "while": "both"},
        "upgrade": upgrade(version),
        "accepts": [ACCEPTS],
        "provides": provides,
        "resources": {"memory_mib": 256, "disk_mib": 512},
        "identity": {"several_issuers": True},
        "advisories": f"{REPOSITORY}/security/advisories",
        "fixes_advisories": fixes,
    }


def validate(document):
    """Raise ValueError, naming the place, unless `document` is valid against the schema."""
    schema = json.loads(SCHEMA.read_text(encoding="utf-8"))
    error = jsonschema.exceptions.best_match(
        jsonschema.Draft202012Validator(schema).iter_errors(document))
    if error is not None:
        raise ValueError(f"REL-2.1: {error.json_path}: {error.message}")


def release_notes(version, rehearsal):
    """Return the text of the release notes; raise ValueError when a release has none."""
    path = ROOT / "spec" / "releases" / f"{version}.md"
    if path.is_file():
        return path.read_text(encoding="utf-8")
    if not rehearsal:
        raise ValueError(f"CIN-4.3: the release notes spec/releases/{version}.md do not exist")
    return ""


def main():
    """Write the sheet of the release the arguments name."""
    parser = argparse.ArgumentParser(description="The release sheet of ceyx.")
    parser.add_argument("--version", required=True)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--folder", required=True)
    parser.add_argument("--rehearsal", action="store_true")
    arguments = parser.parse_args()
    version = arguments.version
    try:
        fixes = advisories.fixed(release_notes(version, arguments.rehearsal))
        document = sheet(version, arguments.commit, arguments.folder, contracts(ROOT), fixes)
        validate(document)
    except ValueError as error:
        print(error)
        return 1
    path = pathlib.Path(arguments.folder) / platforms.sheet_name(version)
    path.write_text(json.dumps(document, indent=2, ensure_ascii=False) + "\n", encoding="utf-8",
                    newline="\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
