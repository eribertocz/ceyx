"""The identity providers of the conformance suite (TST-3.2): Keycloak and Ory Hydra at pinned
versions, in containers, over TLS with an invented authority made for the run.

Each provider runs in a container of its image pinned by digest, on the host network, and is
removed when the tests end. Their certificates are made with `openssl` in a folder of the run;
the authority signs one certificate for `localhost` and `127.0.0.1`, which the providers and the
server under test present. Nothing here is a secret: every password and client secret is
invented for these tests (TST-1.5, CIN-3.4).
"""

import json
import ssl
import subprocess
import time
import urllib.error
import urllib.request
from dataclasses import dataclass
from pathlib import Path

from conformance.security import pki

HERE = Path(__file__).resolve().parent

# Origin (ENG-7.5): no signed list; the registry quay.io, by the tag below; 2026-12-29;
# `docker buildx imagetools inspect quay.io/keycloak/keycloak:26.4.7`.
KEYCLOAK_IMAGE = (
    "quay.io/keycloak/keycloak:26.4.7"
    "@sha256:9409c59bdfb65dbffa20b11e6f18b8abb9281d480c7ca402f51ed3d5977e6007"
)
# Origin (ENG-7.5): no signed list; the registry of Docker, by the tag below; 2026-12-29;
# `docker buildx imagetools inspect oryd/hydra:v2.3.0`.
HYDRA_IMAGE = (
    "oryd/hydra:v2.3.0@sha256:b94007e19a1f7f78157e7f4ea340da8a55b5f104a0f1198755c256f38ef32b4b"
)

KEYCLOAK_PORT = 8543
KEYCLOAK_HTTP_PORT = 8580
HYDRA_PUBLIC_PORT = 4444
HYDRA_ADMIN_PORT = 4445

CLIENT_ID = "ceyx"
CLIENT_SECRET = "invented-client-secret"
SERVER_ADDRESS = "https://ceyx.example"
RETURN_ADDRESS = SERVER_ADDRESS + "/signin/return"
SCOPES = ["openid", "accipiter:discover", "accipiter:query"]
READERS_GROUP = "north-readers"

READY_ATTEMPTS = 120
READY_PAUSE_SECONDS = 1


@dataclass(frozen=True)
class Provider:
    """One running provider: its container, its issuer and, for Hydra, its admin address."""

    container: str
    issuer: str
    admin: str = ""


@dataclass(frozen=True)
class Authority:
    """The files of the invented authority of one run."""

    folder: Path

    @property
    def certificate(self):
        """The certificate of the authority, which every client of the run trusts."""
        return self.folder / "authority.pem"

    @property
    def server_certificate(self):
        """The certificate of `localhost`, signed by the authority."""
        return self.folder / "server.pem"

    @property
    def server_key(self):
        """The private key of the certificate of `localhost`, PKCS #8."""
        return self.folder / "server.key"

    def context(self):
        """A TLS context that trusts the authority alone."""
        return ssl.create_default_context(cafile=str(self.certificate))


def run(command):
    """Runs `command`, failing with its output when it fails."""
    completed = subprocess.run(command, capture_output=True, text=True, check=False)
    if completed.returncode != 0:
        raise RuntimeError(f"{command[0]} failed: {completed.stderr.strip()}")
    return completed.stdout


def pull():
    """Pulls the image of each provider by its digest."""
    for image in (KEYCLOAK_IMAGE, HYDRA_IMAGE):
        run(["docker", "pull", "--quiet", image])


def make_authority(folder):
    """Makes the authority of the run and the certificate of `localhost` in `folder`."""
    folder.mkdir(parents=True, exist_ok=True)
    authority = Authority(folder)
    authority_key = folder / "authority.key"
    request = folder / "server.csr"
    extensions = folder / "server.ext"
    pki.make_authority("Invented test authority", authority_key, authority.certificate)
    pki.request("localhost", authority.server_key, request)
    extensions.write_text(
        "subjectAltName=DNS:localhost,IP:127.0.0.1\n"
        "extendedKeyUsage=serverAuth\n"
        "basicConstraints=critical,CA:FALSE\n"
        "authorityKeyIdentifier=keyid\n",
        encoding="utf-8",
    )
    run(["openssl", "x509", "-req", pki.DIGEST, "-in", str(request), "-CA", str(authority.certificate),
         "-CAkey", str(authority_key), "-CAcreateserial", "-days", "2",
         "-extfile", str(extensions), "-out", str(authority.server_certificate)])
    for path in folder.iterdir():
        path.chmod(0o644)
    return authority


def start_keycloak(authority):
    """Starts Keycloak with the realm `ceyx` of `keycloak/ceyx-realm.json`."""
    name = "ceyx-conformance-keycloak"
    run(["docker", "run", "--detach", "--rm", "--name", name, "--network", "host",
         "--volume", f"{authority.folder}:/etc/x509:ro",
         "--volume", f"{HERE / 'keycloak'}:/opt/keycloak/data/import:ro",
         KEYCLOAK_IMAGE, "start-dev", "--import-realm",
         f"--http-port={KEYCLOAK_HTTP_PORT}", f"--https-port={KEYCLOAK_PORT}",
         "--https-certificate-file=/etc/x509/server.pem",
         "--https-certificate-key-file=/etc/x509/server.key",
         f"--hostname=https://localhost:{KEYCLOAK_PORT}"])
    provider = Provider(name, f"https://localhost:{KEYCLOAK_PORT}/realms/ceyx")
    wait_for_discovery(provider, authority)
    return provider


def start_hydra(authority, return_path=""):
    """Starts Hydra with `hydra/hydra.yml` and a store in memory, and registers the client, whose
    return address ends with `return_path`: that of an issuer entry after the first (REL-5.5)."""
    name = "ceyx-conformance-hydra"
    run(["docker", "run", "--detach", "--rm", "--name", name, "--network", "host",
         "--volume", f"{authority.folder}:/etc/x509:ro",
         "--volume", f"{HERE / 'hydra'}:/etc/hydra:ro",
         "--env", "DSN=memory",
         HYDRA_IMAGE, "serve", "all", "--config", "/etc/hydra/hydra.yml"])
    provider = Provider(
        name,
        f"https://localhost:{HYDRA_PUBLIC_PORT}",
        f"https://localhost:{HYDRA_ADMIN_PORT}",
    )
    wait_for_discovery(provider, authority)
    register_hydra_client(provider, authority, RETURN_ADDRESS + return_path)
    return provider


def register_hydra_client(provider, authority, return_address):
    """Registers the client `ceyx` at Hydra through its admin API, with `return_address`."""
    client = {
        "client_id": CLIENT_ID,
        "client_secret": CLIENT_SECRET,
        "redirect_uris": [return_address],
        "post_logout_redirect_uris": [SERVER_ADDRESS + "/"],
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
        "scope": " ".join(SCOPES),
        "token_endpoint_auth_method": "client_secret_basic",
    }
    request = urllib.request.Request(
        provider.admin + "/admin/clients",
        data=json.dumps(client).encode("utf-8"),
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(request, context=authority.context()) as answer:
        answer.read()


def wait_for_discovery(provider, authority):
    """Waits until the discovery document of `provider` answers 200."""
    address = provider.issuer + "/.well-known/openid-configuration"
    last_error = None
    for _ in range(READY_ATTEMPTS):
        try:
            with urllib.request.urlopen(address, context=authority.context()) as answer:
                if answer.status == 200:
                    return
        except (urllib.error.URLError, ConnectionError) as error:
            last_error = error
        time.sleep(READY_PAUSE_SECONDS)
    logs = subprocess.run(["docker", "logs", provider.container], capture_output=True,
                          text=True, check=False)
    raise RuntimeError(
        f"{provider.container} did not start ({last_error!r}):\n{logs.stdout}{logs.stderr}"
    )


def stop(provider):
    """Stops and removes the container of `provider`."""
    subprocess.run(["docker", "rm", "--force", provider.container], capture_output=True,
                   check=False)
