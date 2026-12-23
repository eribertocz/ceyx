"""The real server `ceyx serve` of one case, and the requests a browser would send it.

The executable is the one `CEYX_BINARY` names. The server stores in a folder of the case, trusts
the invented authority of the run (`SSL_CERT_FILE`), and signs in at the stand-in provider.
Everything it lets out is kept: its standard output and error, every answer it gave (status line,
header lines and body) and the files of its storage, so that a case can search them all.
"""
import http.client
import os
import socket
import ssl
import subprocess
import time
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
READY_WITHIN_SECONDS = 60
READY_PAUSE_SECONDS = 0.2
STOP_WITHIN_SECONDS = 20
REQUEST_TIMEOUT_SECONDS = 30


def free_port():
    """A port of `127.0.0.1` free when asked."""
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def configuration(folder, port, issuer, key_count, extra=""):
    """The configuration of 0.4.0 for the store `folder`, the address `port`, `issuer` and
    `key_count` session keys, read from the variables `SESSION_KEY_0`, `SESSION_KEY_1`…"""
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
        "[accipiter]\naddress = \"https://accipiter.example\"\n"
        f"{extra}"
    )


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

    def __init__(self, folder, certificates, provider, extra="", keys=None, store=None):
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
        text = configuration(self.store, self.port, provider.issuer, len(self.keys), extra)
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

    def __enter__(self):
        binary = os.environ.get(BINARY_VARIABLE)
        if not binary:
            raise RuntimeError(f"{BINARY_VARIABLE} does not name the executable ceyx")
        with self.output.open("wb") as output:
            self.process = subprocess.Popen(
                [binary, "serve", "--config", str(self.configuration)],
                env=self.environment(),
                stdout=output,
                stderr=subprocess.STDOUT,
            )
        self.wait_until_ready()
        return self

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
