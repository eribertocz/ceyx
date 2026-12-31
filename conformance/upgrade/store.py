"""The object store of the check `upgrade` (TST-3.3): SeaweedFS in a container of its image pinned
by digest, over TLS with the invented authority of the run, on a port of this machine only.

The servers sign their requests with the invented keys of the run. The cases read the bucket
without a key, which the store allows for reading alone: the store lives as long as the run and
holds only what the servers under test wrote (TST-1.5)."""
import http.client
import json
import re
import ssl
import subprocess
import time
from pathlib import Path
from urllib.parse import quote, unquote
from xml.sax.saxutils import unescape

from conformance.security.object_store import ACCESS_KEY, BUCKET, SECRET_KEY
from conformance.security.pki import HOST
from conformance.security.server import free_port

# Origin (ENG-7.5): no signed list; the registry of Docker, by the tag below; 2026-12-29;
# `docker buildx imagetools inspect chrislusf/seaweedfs:4.57`.
IMAGE = (
    "chrislusf/seaweedfs:4.57"
    "@sha256:ac75168c58bd25cb9a01ae7e41647373c53a20894ed5696f3aa2d17f12a29e6f"
)
CONTAINER_PREFIX = "ceyx-conformance-upgrade"
PORT = 8333
READY_WITHIN_SECONDS = 60
READY_PAUSE_SECONDS = 0.5
REQUEST_TIMEOUT_SECONDS = 30
KEY = re.compile(r"<Key>(.*?)</Key>", re.DOTALL)
NEXT_PAGE = re.compile(r"<NextContinuationToken>(.*?)</NextContinuationToken>", re.DOTALL)
OK = 200
NOT_FOUND = 404


def docker(*arguments, given=None):
    """Runs `docker` with `arguments`, `given` as its input, failing with its output."""
    completed = subprocess.run(["docker", *arguments], input=given, capture_output=True, text=True,
                               check=False)
    if completed.returncode != 0:
        raise RuntimeError(f"docker {arguments[0]} failed: {completed.stderr.strip()}")
    return completed.stdout


class SeaweedStore:
    """The store of one run, with the certificates of `certificates`; its files in `folder`."""

    def __init__(self, folder, certificates):
        self.folder = Path(folder)
        self.certificates = certificates
        self.port = free_port()
        self.container = f"{CONTAINER_PREFIX}-{self.port}"
        self.endpoint = f"https://{HOST}:{self.port}"
        self.context = ssl.create_default_context(cafile=str(certificates.authority))

    def __enter__(self):
        self.folder.mkdir(parents=True)
        for source, name in ((self.certificates.certificate, "server.pem"),
                             (self.certificates.key, "server.key")):
            (self.folder / name).write_bytes(source.read_bytes())
        keys = [{"accessKey": ACCESS_KEY, "secretKey": SECRET_KEY}]
        identities = [
            {"name": "ceyx", "credentials": keys, "actions": ["Read", "Write", "List"]},
            {"name": "anonymous", "actions": ["Read", "List"]},
        ]
        (self.folder / "s3.json").write_text(json.dumps({"identities": identities}), encoding="utf-8")
        for path in self.folder.iterdir():
            path.chmod(0o644)
        docker("run", "--detach", "--rm", "--name", self.container,
               "--publish", f"127.0.0.1:{self.port}:{PORT}",
               "--volume", f"{self.folder}:/etc/ceyx:ro", IMAGE,
               "server", "-dir=/data", "-s3", f"-s3.port={PORT}", "-s3.config=/etc/ceyx/s3.json",
               "-s3.cert.file=/etc/ceyx/server.pem", "-s3.key.file=/etc/ceyx/server.key")
        try:
            self.create_bucket()
        except BaseException:
            self.__exit__()
            raise
        return self

    def __exit__(self, *_details):
        subprocess.run(["docker", "rm", "--force", self.container], capture_output=True, check=False)

    def create_bucket(self):
        """Creates the bucket of the run, once the store takes it, and waits until it lists it."""
        deadline = time.monotonic() + READY_WITHIN_SECONDS
        while time.monotonic() < deadline:
            try:
                docker("exec", "--interactive", self.container, "weed", "shell",
                       given=f"s3.bucket.create -name {BUCKET}\n")
                if self.get("?list-type=2")[0] == OK:
                    return
            except (OSError, RuntimeError, http.client.HTTPException):
                """The store is starting."""
            time.sleep(READY_PAUSE_SECONDS)
        raise RuntimeError(f"the store did not start: {docker('logs', self.container)[-2000:]}")

    def get(self, path, connection=None):
        """The status and the body of `GET` of `path` in the bucket, over `connection` if given."""
        used = connection or self.connection()
        try:
            used.request("GET", f"/{BUCKET}/{path}")
            response = used.getresponse()
            return response.status, response.read()
        finally:
            if connection is None:
                used.close()

    def connection(self):
        """A connection to the store."""
        return http.client.HTTPSConnection(
            HOST, self.port, context=self.context, timeout=REQUEST_TIMEOUT_SECONDS
        )

    def names(self, connection):
        """The name of every object of the bucket."""
        found, token = [], ""
        while True:
            status, body = self.get(f"?list-type=2&encoding-type=url{token}", connection)
            if status != OK:
                raise RuntimeError(f"the list of the bucket answered {status}")
            page = body.decode("utf-8")
            found += [unquote(unescape(name)) for name in KEY.findall(page)]
            following = NEXT_PAGE.search(page)
            if following is None:
                return found
            token = f"&continuation-token={quote(unescape(following[1]), safe='')}"

    def stored(self):
        """Every object of the bucket, as bytes, by name. An object deleted while they are read
        is left out."""
        connection = self.connection()
        try:
            objects = {}
            for name in self.names(connection):
                status, body = self.get(quote(name), connection)
                if status == OK:
                    objects[name] = body
                elif status != NOT_FOUND:
                    raise RuntimeError(f"{name} answered {status}")
            return objects
        finally:
            connection.close()
