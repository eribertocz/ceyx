"""The real server `ceyx serve` of one case, and the requests a browser would send it.

The executable is the one `CEYX_BINARY` names. The server stores in a folder of the case, trusts
the invented authority of the run (`SSL_CERT_FILE`), and signs in at the stand-in provider.
Everything it lets out is kept: its standard output and error, every answer it gave (status line,
header lines and body) and the files of its storage, so that a case can search them all.
"""
import base64
import http.client
import json
import os
import re
import signal
import socket
import ssl
import subprocess
import time
import urllib.request
from pathlib import Path
from urllib.parse import urlencode

from conformance.security.pki import HOST
from conformance.security.provider import CLIENT_ID

BINARY_VARIABLE = "CEYX_BINARY"
# Invented secrets of the run (TST-1.5).
CLIENT_SECRET = "invented-client-secret-of-the-security-run"
SESSION_KEY = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f"
# An invented Ed25519 key in PKCS #8, as PEM, that signs the digests of the activity log.
SIGNING_KEY = ("-----BEGIN PRIVATE KEY-----\n"
               "MC4CAQAwBQYDK2VwBCIEIAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8g\n"
               "-----END PRIVATE KEY-----\n")
READERS_GROUP = "invented-readers"
# The name of an Accipiter that nobody calls.
ACCIPITER_RESOURCE = "https://accipiter.example"
ROOT = Path(__file__).resolve().parents[2]
# The test implementation of Accipiter (PRF-2.12): the variable that names it, and where it is built.
LABORATORY_VARIABLE = "CEYX_LABORATORY"
LABORATORY = ROOT / "target" / "perf" / "release" / "laboratory"
# The life of an access token for Accipiter, which takes none of more than an hour (SGN-5.2).
ACCIPITER_TOKEN_SECONDS = 1800
READY_WITHIN_SECONDS = 60
READY_PAUSE_SECONDS = 0.2
STOP_WITHIN_SECONDS = 20
REQUEST_TIMEOUT_SECONDS = 30
# The signal to stop (ADM-7.14). On Windows it reaches a group of processes, so the server has one
# of its own, or the test would stop too.
STOP_SIGNAL = getattr(signal, "CTRL_BREAK_EVENT", signal.SIGTERM)
NEW_PROCESS_GROUP = getattr(subprocess, "CREATE_NEW_PROCESS_GROUP", 0)
# The form of a record of the technical log (REL-4.6, ADM-6.9).
TIMESTAMP = re.compile(r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}\.[0-9]{3}Z")
LEVELS = {"error", "warn", "info"}
OTHER_MEMBERS = {"request_id", "code", "place", "neighbor_code", "neighbor_status", "neighbor_request_id"}


def record_of(line):
    """The record the output line `line` is, failing when it is not one of REL-4.6."""
    record = json.loads(line)
    members = list(record)
    if members[:3] != ["timestamp", "level", "message"]:
        raise AssertionError(f"not a record: {line!r}")
    if not TIMESTAMP.fullmatch(record["timestamp"]) or record["level"] not in LEVELS:
        raise AssertionError(f"a record out of its form: {line!r}")
    unknown = set(members[3:]) - OTHER_MEMBERS
    if unknown:
        raise AssertionError(f"members no record has: {unknown}")
    return record


def free_port():
    """A port of `127.0.0.1` free when asked."""
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def configuration(folder, port, issuer, key_count, extra="", accipiter=None):
    """The configuration of 0.5.0 for the store `folder`, the address `port`, `issuer` and
    `key_count` session keys, read from the variables `SESSION_KEY_0`, `SESSION_KEY_1`… Without the address
    `accipiter` the installation has no Accipiter, and is ready without it (ADM-6.16)."""
    neighbor = f"address = \"{accipiter}\"" if accipiter else f"resource = \"{ACCIPITER_RESOURCE}\""
    keys = ", ".join(f"{{ env = \"SESSION_KEY_{index}\" }}" for index in range(key_count))
    return (
        f"[storage]\nfolder = '{folder}'\n\n"
        f"[server]\naddress = \"https://{HOST}:{port}\"\nlisten_port = {port}\n"
        "tls_certificate = { env = \"TLS_CERTIFICATE\" }\ntls_key = { env = \"TLS_KEY\" }\n\n"
        f"[[identity.issuers]]\nid = \"people\"\nissuer = \"{issuer}\"\nclient_id = \"{CLIENT_ID}\"\n"
        "client_secret = { env = \"CLIENT_SECRET\" }\n\n"
        f"[roles]\nreaders = [\"{READERS_GROUP}\"]\n\n"
        f"[keys]\nsessions = [{keys}]\n"
        "signing = [{ env = \"SIGNING_KEY\" }]\n\n"
        f"[accipiter]\n{neighbor}\n"
        f"{extra}"
    )


def laboratory_program():
    """The path of the laboratory, built when nobody built it: `just laboratory` does the same."""
    program = Path(os.environ.get(LABORATORY_VARIABLE, LABORATORY))
    if not program.exists():
        subprocess.run(
            ["cargo", "build", "--locked", "--release", "--manifest-path", str(ROOT / "perf" / "Cargo.toml"),
             "--package", "ceyx-perf-laboratory", "--target-dir", str(ROOT / "target" / "perf")],
            check=True)
    return program


class Laboratory:
    """The test implementation of Accipiter, with the certificate of the run."""

    def __init__(self, certificates):
        self.process = subprocess.Popen(
            [str(laboratory_program()), "--with-parent", "--fixtures", "dashboard_a",
             "--certificate", str(certificates.certificate), "--key", str(certificates.key)],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        addresses = json.loads(self.process.stdout.readline())
        self.address = addresses["address"]
        self.control = addresses["control"]

    def __enter__(self):
        return self

    def __exit__(self, *_details):
        self.process.stdin.close()
        self.process.wait()
        self.process.stdout.close()

    def case(self, **case):
        """Asks the case `case`."""
        request = urllib.request.Request(f"{self.control}/case", json.dumps(case).encode(), method="PUT")
        with urllib.request.urlopen(request) as answer:
            if answer.status != 204:
                raise AssertionError(answer.read())


def part(document):
    """`document` as a part of a JWT."""
    return base64.urlsafe_b64encode(json.dumps(document).encode()).rstrip(b"=").decode("ascii")


def subject_of(id_token):
    """The `sub` of `id_token`."""
    claims = id_token.split(".")[1]
    return json.loads(base64.urlsafe_b64decode(claims + "=" * (-len(claims) % 4)))["sub"]


def give_tokens_of_accipiter(provider, address):
    """Makes `provider` give access tokens that the Accipiter at `address` takes (SGN-5.2)."""
    tokens = provider.tokens

    def for_accipiter(id_token):
        now = int(time.time())
        claims = {"sub": subject_of(id_token), "aud": address, "iat": now, "exp": now + ACCIPITER_TOKEN_SECONDS}
        access = provider.keep(f"{part({'alg': 'none'})}.{part(claims)}.invented-signature")
        return {**tokens(id_token), "access_token": access, "expires_in": ACCIPITER_TOKEN_SECONDS}

    provider.tokens = for_accipiter


class Answer:
    """One answer of the server: its status, its header lines and its body."""

    def __init__(self, status, headers, body):
        self.status = status
        self.headers = headers
        self.body = body

    def header(self, name):
        """The value of the first header line `name`, or `None`."""
        for found, value in self.headers:
            if found.lower() == name.lower():
                return value
        return None

    def cookies(self):
        """The cookies the answer sets, by name, as `name=value` before the attributes."""
        cookies = {}
        for found, value in self.headers:
            if found.lower() == "set-cookie":
                name, _, rest = value.partition("=")
                cookies[name] = rest.split(";", 1)[0]
        return cookies

    def text(self):
        """The whole answer as text, as it would be searched."""
        lines = [str(self.status)] + [f"{name}: {value}" for name, value in self.headers]
        return "\n".join(lines) + "\n\n" + self.body.decode("utf-8", "replace")


class Server:
    """`ceyx serve` for one case, in `folder`, signing in at `provider`."""

    def __init__(self, folder, certificates, provider, extra="", keys=None, store=None, accipiter=None):
        self.folder = Path(folder)
        self.folder.mkdir(parents=True, exist_ok=True)
        self.store = Path(store) if store else self.folder / "store"
        self.keys = keys or [SESSION_KEY]
        self.store.mkdir(parents=True, exist_ok=True)
        self.port = free_port()
        self.origin = f"https://{HOST}:{self.port}"
        self.certificates = certificates
        self.answers = []
        self.output = self.folder / "output.txt"
        path = self.folder / "ceyx.toml"
        text = configuration(self.store, self.port, provider.issuer, len(self.keys), extra, accipiter)
        path.write_text(text, encoding="utf-8")
        self.configuration = path
        self.process = None
        self.context = ssl.create_default_context(cafile=str(certificates.authority))

    def environment(self):
        """The environment of the server: the secrets of the run and the invented authority."""
        environment = dict(os.environ)
        environment.update(
            TLS_CERTIFICATE=self.certificates.certificate.read_text(encoding="ascii"),
            TLS_KEY=self.certificates.key.read_text(encoding="ascii"),
            CLIENT_SECRET=CLIENT_SECRET,
            SSL_CERT_FILE=str(self.certificates.authority),
        )
        for index, key in enumerate(self.keys):
            environment[f"SESSION_KEY_{index}"] = key
        environment["SIGNING_KEY"] = SIGNING_KEY
        return environment

    def launch(self):
        """Starts the server, without waiting for anything of it."""
        binary = os.environ.get(BINARY_VARIABLE)
        if not binary:
            raise RuntimeError(f"{BINARY_VARIABLE} does not name the executable ceyx")
        with self.output.open("wb") as output:
            self.process = subprocess.Popen(
                [binary, "serve", "--config", str(self.configuration)],
                env=self.environment(),
                stdout=output,
                stderr=subprocess.STDOUT,
                creationflags=NEW_PROCESS_GROUP,
            )

    def __enter__(self):
        self.launch()
        self.wait_until_ready()
        return self

    def ask_to_stop(self):
        """Sends the signal to stop of the platform (ADM-7.14), as a service manager does."""
        self.process.send_signal(STOP_SIGNAL)

    def records(self):
        """Every line the server wrote to its standard output and error, each a record of the
        technical log (REL-4.6, REL-4.7)."""
        return [record_of(line) for line in self.printed().splitlines()]

    def messages(self):
        """The `message` of each record."""
        return [record["message"] for record in self.records()]

    def __exit__(self, *_details):
        if self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(STOP_WITHIN_SECONDS)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()

    def wait_until_ready(self):
        """Waits until `/readyz` answers 200, failing when the server stops or takes too long."""
        deadline = time.monotonic() + READY_WITHIN_SECONDS
        while time.monotonic() < deadline:
            if self.process.poll() is not None:
                raise RuntimeError(f"ceyx serve stopped: {self.printed()}")
            try:
                if self.request("GET", "/readyz", keep=False).status == 200:
                    return
            except OSError:
                pass
            time.sleep(READY_PAUSE_SECONDS)
        raise RuntimeError(f"ceyx serve was not ready: {self.printed()}")

    def printed(self):
        """Everything the server wrote to its standard output and error so far."""
        return self.output.read_text(encoding="utf-8", errors="replace")

    def request(self, method, target, headers=None, body=None, keep=True):
        """Sends one request and returns its [`Answer`], kept unless `keep` is false."""
        connection = http.client.HTTPSConnection(
            HOST, self.port, context=self.context, timeout=REQUEST_TIMEOUT_SECONDS
        )
        try:
            connection.request(method, target, body=body, headers=headers or {})
            response = connection.getresponse()
            answer = Answer(response.status, response.getheaders(), response.read())
        finally:
            connection.close()
        if keep:
            self.answers.append(answer)
        return answer

    def navigate(self, target, cookies=None, site="same-origin"):
        """A top-level navigation of a browser to `target`, with `cookies` and `Sec-Fetch-Site`
        `site`."""
        headers = {"Sec-Fetch-Site": site, "Sec-Fetch-Mode": "navigate", "Sec-Fetch-Dest": "document"}
        if cookies:
            headers["Cookie"] = "; ".join(f"{name}={value}" for name, value in cookies.items())
        return self.request("GET", target, headers)

    def api(self, method, target, cookies=None, extra_headers=None, body=None):
        """A request of the browser application to the API, with `cookies`."""
        headers = {"Ceyx-Request": "act", "Origin": self.origin, "Sec-Fetch-Site": "same-origin"}
        if cookies:
            headers["Cookie"] = "; ".join(f"{name}={value}" for name, value in cookies.items())
        headers.update(extra_headers or {})
        return self.request(method, target, headers, body)

    def return_address(self, query):
        """The return from the provider with the parameters `query`."""
        return f"/signin/return?{urlencode(query)}"

    def stored(self):
        """Every file of the store, as bytes, by path."""
        return {
            str(path.relative_to(self.store)): path.read_bytes()
            for path in sorted(self.store.rglob("*"))
            if path.is_file()
        }
