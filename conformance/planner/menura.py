"""The released `menura`, and what it says of a model and of a query (criterion 3 of the planner).

Its archive for Linux is downloaded from the release that `menura.toml` pins, compared with the
SHA-256 there and with the signed list of the release, and only then unpacked and run (ENG-7.5).
Without it nothing is skipped: the check fails. On a machine that may not download it, the variable
`CEYX_MENURA` names a program of the same version that was built from its sources.
"""
import json
import os
import re
import subprocess
import sys
import tarfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
for scripts in ("ci", "release"):
    sys.path.insert(0, str(ROOT / "scripts" / scripts))

from checked_download import SHA_256, compared, download  # The scripts of the repository are not a package.
from checksums import matches_sums
from signature import ISSUER, run

PIN = Path(__file__).resolve().parent / "menura.toml"
MODELS = Path(__file__).resolve().parent / "models"
REPOSITORY = "eribertocz/menura"
WORKFLOW = ".github/workflows/release-distribution.yml"
PROGRAM_VARIABLE = "CEYX_MENURA"
QUERY_CONTRACT = {"contract": "menura.query", "contract_version": "1.4.0"}


class MenuraRefused(ValueError):
    """The program is not the one the repository pins; the message says why."""


def verified_archive(folder, version, sha256, fetch=download, run_command=run):
    """Return the path in `folder` of the archive of the release `version`, once it is `sha256` and
    the signed list of the release says the same."""
    name = f"menura-{version}-linux-x86-64.tar.gz"
    listed = f"menura-{version}-sha256sums.txt"
    if not SHA_256.fullmatch(sha256):
        # Before anything is downloaded: what could not be compared is not asked for.
        raise MenuraRefused(f"ENG-7.5: {PIN.name} pins no SHA-256 of {name}")
    release = f"https://github.com/{REPOSITORY}/releases/download/v{version}"
    archive = folder / name
    archive.write_bytes(compared(fetch(f"{release}/{name}"), sha256, name))
    for signed in (listed, f"{listed}.sigstore.json"):
        (folder / signed).write_bytes(fetch(f"{release}/{signed}"))
    run_command(["gh", "attestation", "verify", str(folder / listed),
                 "--bundle", str(folder / f"{listed}.sigstore.json"), "--repo", REPOSITORY,
                 "--cert-identity",
                 f"https://github.com/{REPOSITORY}/{WORKFLOW}@refs/tags/v{version}",
                 "--cert-oidc-issuer", ISSUER, "--deny-self-hosted-runners"])
    if not matches_sums(archive, (folder / listed).read_text(encoding="utf-8")):
        raise MenuraRefused(f"ENG-7.5: {listed} does not give {name} the SHA-256 of the pin")
    return archive


def obtained(folder):
    """Return the path of the program, downloaded into `folder` when the machine names none."""
    pin = tomllib.loads(PIN.read_text(encoding="utf-8"))
    version = pin["version"]
    named = os.environ.get(PROGRAM_VARIABLE)
    if named:
        program = Path(named)
    else:
        with tarfile.open(verified_archive(folder, version, pin["sha256"])) as files:
            files.extractall(folder / "menura", filter="data")
        program = folder / "menura" / "menura"
    said = subprocess.run([program, "--version"], capture_output=True, text=True, check=True).stdout
    if said.strip() != f"menura {version}":
        raise MenuraRefused(f"the program is {said.strip()!r}, not menura {version}")
    return program


class Model:
    """A published model, as one person sees it."""

    def __init__(self, program, name, folder):
        self.name = name
        self.program = program
        self.files = MODELS / name
        self.query = folder / f"{name}.json"
        self.catalog = catalog_of(self.ask("describe"), name)

    def ask(self, command, *more):
        """The document the program writes for `command`, a compile error included."""
        files = {"--model": "model.yaml", "--catalog-schema": "catalog-schema.json",
                 "--security-context": "security-context.json"}
        named = [part for option, name in files.items() for part in (option, self.files / name)]
        result = subprocess.run([self.program, command, *named, *more], capture_output=True,
                                text=True, check=False)
        if result.returncode not in (0, 1):
            raise MenuraRefused(f"menura {command} ended with {result.returncode}: {result.stderr}")
        return json.loads(result.stdout)

    def compiled(self, query, session):
        """What Menura makes of `query`, the member `query` of a request, in `session`."""
        self.query.write_text(json.dumps({**QUERY_CONTRACT, "query": query, **session}),
                              encoding="utf-8")
        return self.ask("compile", "--query", self.query)


def catalog_of(described, name):
    """The `accipiter.catalog` that Accipiter gives of the model description `described` (its
    contract `catalog.md`)."""
    def item(entry):
        renamed = {"type": entry["logical_type"], "grains": entry.get("time_grains", [])}
        kept = ("reference", "id", "label", "is_time", "kind", "reachable_datasets")
        return {**{key: entry[key] for key in kept if key in entry}, **renamed}

    return {
        "contract": "accipiter.catalog", "contract_version": "1.0.0", "language": "und",
        "catalog_version": described["model_hash"], "model": name,
        "datasets": [{"reference": dataset["name"], "fields": [item(entry) for entry
                                                              in dataset["fields"]]}
                     for dataset in described["datasets"]],
        "metrics": [item(entry) for entry in described["metrics"]],
    }


def outside_literals(sql):
    """`sql` without the numbers of its parameters: what no value may change."""
    return re.sub(r"\$[0-9]+", "$", sql)
