"""The server under test, `ceyx serve`, configured against one identity provider (TST-3.2), and
`ceyx check` with the same configuration.

The executable is `target/debug/ceyx` unless `CEYX_EXECUTABLE` names another. It trusts the
invented authority of the run alone, through `SSL_CERT_FILE`, which the system's roots honor.
"""

import json
import os
import socket
import subprocess
import time
from dataclasses import dataclass
from pathlib import Path

from conformance.identity.agent import Agent
from conformance.identity.providers import (
    CLIENT_ID,
    CLIENT_SECRET,
    READERS_GROUP,
    READY_ATTEMPTS,
    READY_PAUSE_SECONDS,
    SERVER_ADDRESS,
)

ROOT = Path(__file__).resolve().parent.parent.parent
EXECUTABLE = Path(os.environ.get("CEYX_EXECUTABLE", ROOT / "target" / "debug" / "ceyx"))
SESSION_KEY = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f"
# An invented Ed25519 key in PKCS #8, as PEM, that signs the digests of the activity log.
SIGNING_KEY = ("-----BEGIN PRIVATE KEY-----\n"
               "MC4CAQAwBQYDK2VwBCIEIAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8g\n"
               "-----END PRIVATE KEY-----\n")
STOP_SECONDS = 15
ACCIPITER_ADDRESS = "https://accipiter.example"


def free_port():
    """A port of the loopback address that is free now."""
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


@dataclass
class Server:
    """One configuration of the server under test against the provider of `issuer` and, when
    `second` gives its `id`, its issuer and its prefix of the groups, another (REL-5.1)."""

    folder: Path
    issuer: str
    authority: object
    second: tuple = ()
    port: int = 0
    process: object = None

    def __post_init__(self):
        self.port = free_port()
        (self.folder / "store").mkdir(parents=True, exist_ok=True)
        self.configuration.write_text(self.configuration_text(), encoding="utf-8")

    @property
    def configuration(self):
        """The path of the configuration."""
        return self.folder / "ceyx.toml"

    @property
    def output(self):
        """The path of what the server writes."""
        return self.folder / "output.txt"

    def second_entry(self):
        """The entry of the second provider, or nothing."""
        if not self.second:
            return ""
        entry, issuer, prefix = self.second
        return (
            f'[[identity.issuers]]\nid = "{entry}"\nissuer = "{issuer}"\nclient_id = "{CLIENT_ID}"\n'
            f'client_secret = {{ env = "CLIENT_SECRET" }}\ngroup_prefix = "{prefix}"\n\n'
        )

    def readers(self):
        """The groups of the readers: theirs at each provider."""
        prefixes = ["", self.second[2]] if self.second else [""]
        return ", ".join(f'"{prefix}{READERS_GROUP}"' for prefix in prefixes)

    def configuration_text(self):
        """The configuration of 0.4.0: the store in the folder, TLS with the certificate of
        `localhost`, the provider as issuer, and the readers' group as the role of readers."""
        return (
            f"[storage]\nfolder = '{self.folder / 'store'}'\n\n"
            f'[server]\naddress = "{SERVER_ADDRESS}"\nlisten_port = {self.port}\n'
            'tls_certificate = { env = "TLS_CERTIFICATE" }\ntls_key = { env = "TLS_KEY" }\n\n'
            f'[[identity.issuers]]\nid = "people"\nissuer = "{self.issuer}"\nclient_id = "{CLIENT_ID}"\n'
            'client_secret = { env = "CLIENT_SECRET" }\n\n'
            f"{self.second_entry()}"
            f"[roles]\nreaders = [{self.readers()}]\n\n"
            '[keys]\nsessions = [{ env = "SESSION_KEY" }]\n'
            'signing = [{ env = "SIGNING_KEY" }]\n\n'
            f'[accipiter]\nresource = "{ACCIPITER_ADDRESS}"\n'
        )

    def environment(self):
        """The variables of the executable: its secrets and the authority it trusts."""
        return {
            **os.environ,
            "SSL_CERT_FILE": str(self.authority.certificate),
            "TLS_CERTIFICATE": self.authority.server_certificate.read_text(encoding="utf-8"),
            "TLS_KEY": self.authority.server_key.read_text(encoding="utf-8"),
            "CLIENT_SECRET": CLIENT_SECRET,
            "SESSION_KEY": SESSION_KEY,
            "SIGNING_KEY": SIGNING_KEY,
        }

    def check(self):
        """Runs `ceyx check` with the configuration; gives the finished process."""
        return subprocess.run(
            [str(EXECUTABLE), "check", "--config", str(self.configuration)],
            capture_output=True,
            text=True,
            env=self.environment(),
            check=False,
        )

    def start(self):
        """Starts `ceyx serve` and waits until it is ready (`/readyz` answers 200)."""
        with self.output.open("wb") as output:
            self.process = subprocess.Popen(
                [str(EXECUTABLE), "serve", "--config", str(self.configuration)],
                stdout=output,
                stderr=subprocess.STDOUT,
                env=self.environment(),
            )
        probe = Agent(self.authority.context(), self.port)
        for _ in range(READY_ATTEMPTS):
            if self.process.poll() is not None:
                break
            try:
                if probe.request("GET", SERVER_ADDRESS + "/readyz").status == 200:
                    return
            except OSError:
                pass
            time.sleep(READY_PAUSE_SECONDS)
        output = self.stop()
        raise RuntimeError(f"ceyx serve did not become ready:\n{output}")

    def stop(self):
        """Stops the server; gives what it wrote."""
        if self.process is None:
            return ""
        if self.process.poll() is None:
            self.process.terminate()
        try:
            self.process.wait(timeout=STOP_SECONDS)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()
        self.process = None
        return self.output.read_text(encoding="utf-8", errors="replace")

    def sign_in_lines(self):
        """The `message` and the level of each line the sign-ins left in the log so far (SGN-12)."""
        lines = self.output.read_text(encoding="utf-8").splitlines()
        records = [json.loads(line) for line in lines]
        return [(record["message"], record["level"]) for record in records
                if record["message"].startswith("sign_in_")]
