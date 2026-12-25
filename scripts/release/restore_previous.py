#!/usr/bin/env python3
"""The restore of the previous version's archive (CIN-4.7, STO-11.11).

With the executable of the previous release, it makes an empty folder store and `ceyx backup`
of it; then, with the new executable, `ceyx restore` of that archive into an empty folder and
`ceyx storage check` of the result. It fails unless the three succeed, and prints the output
of the command that failed.

Each store is configured as its executable's version reads it. The secrets the configuration
of 0.4.0 names are made for this run only and given in variables: a self-signed certificate of
`ceyx.example` and a signing key by `openssl`, and random bits for the client and session keys. The identity
provider is under `.invalid`: no command here calls it.

Usage: python3 scripts/release/restore_previous.py --previous <executable>
       --previous-version <X.Y.Z> --current <executable> --work <empty folder>
"""
import argparse
import os
import pathlib
import secrets
import subprocess
import sys
from typing import NamedTuple

STORAGE_ONLY = "[storage]\nfolder = '{folder}'\n"
VERSION_0_2_0 = (
    "[storage]\nfolder = '{folder}'\n\n"
    "[server]\naddress = \"https://ceyx.example\"\nlisten = \"127.0.0.1:8443\"\n"
    "tls_certificate = { env = \"TLS_CERTIFICATE\" }\ntls_key = { env = \"TLS_KEY\" }\n\n"
    "[identity]\nissuer = \"https://issuer.invalid\"\nclient_id = \"ceyx\"\n"
    "client_secret = { env = \"CLIENT_SECRET\" }\n\n"
    "[keys]\nsessions = [{ env = \"SESSION_KEY\" }]\n\n"
    "[accipiter]\nresource = \"https://accipiter.example\"\n"
)
VERSION_0_3_0 = VERSION_0_2_0.replace(
    "[{ env = \"SESSION_KEY\" }]\n", "[{ env = \"SESSION_KEY\" }]\nsigning = [{ env = \"SIGNING_KEY\" }]\n"
)
# 0.4.0 has one listening port, a list of issuers and the address of Accipiter (REL-3.1, REL-3.9).
VERSION_0_4_0 = (
    "[storage]\nfolder = '{folder}'\n\n"
    "[server]\naddress = \"https://ceyx.example\"\nlisten_port = 8443\n"
    "tls_certificate = { env = \"TLS_CERTIFICATE\" }\ntls_key = { env = \"TLS_KEY\" }\n\n"
    "[[identity.issuers]]\nid = \"people\"\nissuer = \"https://issuer.invalid\"\n"
    "client_id = \"ceyx\"\nclient_secret = { env = \"CLIENT_SECRET\" }\n\n"
    "[keys]\nsessions = { env = \"SESSION_KEY\" }\nsigning = { env = \"SIGNING_KEY\" }\n\n"
    "[accipiter]\naddress = \"https://accipiter.example\"\n"
)
# The configuration of a store folder as each version reads it.
CONFIGURATIONS = {
    "0.1.0": STORAGE_ONLY,
    "0.2.0": VERSION_0_2_0,
    "0.3.0": VERSION_0_3_0,
    "0.4.0": VERSION_0_4_0,
}
CURRENT_CONFIGURATION = VERSION_0_4_0


class Step(NamedTuple):
    """One command of the restore: what it is called and its arguments."""

    name: str
    command: list


def store(work, name, template):
    """Make the empty store folder `name` in `work` and its configuration; return its path."""
    folder = pathlib.Path(work) / f"{name}-store"
    folder.mkdir(parents=True)
    path = pathlib.Path(work) / f"{name}.toml"
    path.write_text(template.replace("{folder}", str(folder)), encoding="utf-8", newline="\n")
    return str(path)


def plan(previous, previous_version, current, work):
    """Return the three steps of the restore, after making their folders and configurations.

    Raises ValueError for a previous version whose configuration this script does not know.
    """
    if previous_version not in CONFIGURATIONS:
        raise ValueError(f"CIN-4.7: no configuration of version {previous_version}")
    old = store(work, "previous", CONFIGURATIONS[previous_version])
    new = store(work, "current", CURRENT_CONFIGURATION)
    archive = str(pathlib.Path(work) / "previous.zip")
    return [
        Step("ceyx backup", [previous, "backup", "--config", old, "--archive", archive]),
        Step("ceyx restore",
             [current, "restore", "--config", new, "--archive", archive, "--confirm"]),
        Step("ceyx storage check", [current, "storage", "check", "--config", new]),
    ]


def execute(steps, run):
    """Run each step with `run`, which returns its exit code and output, until one fails.

    Return None when all succeed, else what failed and its output.
    """
    for step in steps:
        code, output = run(step.command)
        if code != 0:
            return f"CIN-4.7: {step.name} exited with {code}\n{output}"
    return None


def secret_variables(work):
    """Return the variables of the secrets of the configurations, made for this run."""
    certificate = pathlib.Path(work) / "certificate.pem"
    key = pathlib.Path(work) / "key.pem"
    subprocess.run(
        ["openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1",
         "-nodes", "-subj", "/CN=ceyx.example", "-addext", "subjectAltName=DNS:ceyx.example",
         "-days", "2", "-keyout", str(key), "-out", str(certificate)],
        capture_output=True, check=True,
    )
    signing = subprocess.run(["openssl", "genpkey", "-algorithm", "ed25519"],
                             capture_output=True, text=True, check=True)
    return {
        "TLS_CERTIFICATE": certificate.read_text(encoding="utf-8"),
        "TLS_KEY": key.read_text(encoding="utf-8"),
        "CLIENT_SECRET": secrets.token_hex(16),
        "SESSION_KEY": secrets.token_hex(32),
        "SIGNING_KEY": signing.stdout,
    }


def process_runner(variables):
    """Return a `run` for `execute` that runs a process with `variables` and no `CEYX_CONFIG`."""
    environment = {name: value for name, value in os.environ.items() if name != "CEYX_CONFIG"}
    environment.update(variables)

    def run(command):
        result = subprocess.run(command, capture_output=True, text=True, check=False,
                                env=environment)
        return result.returncode, result.stdout + result.stderr

    return run


def main():
    """Run the restore the arguments describe."""
    parser = argparse.ArgumentParser(description="The restore of the previous version's archive.")
    parser.add_argument("--previous", required=True)
    parser.add_argument("--previous-version", required=True)
    parser.add_argument("--current", required=True)
    parser.add_argument("--work", required=True)
    arguments = parser.parse_args()
    work = pathlib.Path(arguments.work)
    work.mkdir(parents=True, exist_ok=True)
    if any(work.iterdir()):
        print(f"CIN-4.7: the folder {work} is not empty")
        return 1
    try:
        steps = plan(arguments.previous, arguments.previous_version, arguments.current, work)
    except ValueError as error:
        print(error)
        return 1
    failure = execute(steps, process_runner(secret_variables(work)))
    if failure is not None:
        print(failure)
        return 1
    print("CIN-4.7: the archive of", arguments.previous_version, "was restored and checked")
    return 0


if __name__ == "__main__":
    sys.exit(main())
