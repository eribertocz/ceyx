"""A stand-in S3-compatible object store over HTTPS, for the cases where two `ceyx serve` share
one store (a local folder serves one server only, STO-4.3), and `ceyx serve` on it.

The store answers the four operations Ceyx uses (STO-4.6, STO-4.8, STO-4.12): a create with
`If-None-Match: *` that answers 412 when the object exists, a read, a delete and a list of
version 2 in one page. It does not check signatures: the invented keys of the run are not what
the cases test. Every object is kept in memory, so that a case can search them all (SGN-1.3).
"""
import ssl
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, unquote, urlsplit
from xml.sax.saxutils import escape

from conformance.security.pki import HOST
from conformance.security.server import Server

BUCKET = "invented-bucket"
# Invented keys of the run (TST-1.5); the store does not check them.
ACCESS_KEY = "invented-access-key-of-the-security-run"
SECRET_KEY = "invented-secret-key-of-the-security-run"
PRECONDITION_FAILED = 412


class ObjectStore:
    """The stand-in store, served on a free port of `localhost` with `certificates`."""

    def __init__(self, certificates):
        self.objects = {}
        self.lock = threading.Lock()
        self.server = ThreadingHTTPServer(("127.0.0.1", 0), handler_for(self))
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(str(certificates.certificate), str(certificates.key))
        self.server.socket = context.wrap_socket(self.server.socket, server_side=True)
        self.endpoint = f"https://{HOST}:{self.server.server_address[1]}"
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *_details):
        self.server.shutdown()
        self.server.server_close()

    def stored(self):
        """Every object of the store, as bytes, by key."""
        with self.lock:
            return dict(self.objects)

    def create(self, key, body):
        """Creates `key` unless it exists; the status of the answer."""
        with self.lock:
            if key in self.objects:
                return PRECONDITION_FAILED
            self.objects[key] = body
            return 200

    def delete(self, key):
        """Deletes `key`, present or not."""
        with self.lock:
            self.objects.pop(key, None)

    def listed(self, prefix):
        """The list of the keys that start with `prefix`, in one page."""
        with self.lock:
            keys = sorted(key for key in self.objects if key.startswith(prefix))
        contents = "".join(f"<Contents><Key>{escape(key)}</Key></Contents>" for key in keys)
        return (
            '<?xml version="1.0" encoding="UTF-8"?>'
            f"<ListBucketResult><IsTruncated>false</IsTruncated>{contents}</ListBucketResult>"
        ).encode("utf-8")


def handler_for(store):
    """The request handler class of `store`."""

    class Handler(BaseHTTPRequestHandler):
        """Answers the operations of storage on the bucket of the run, over kept connections as
        a real store does: a connection per request would make the servers fall behind."""

        protocol_version = "HTTP/1.1"
        disable_nagle_algorithm = True

        def key(self):
            """The key of the request's object, or `None` for the bucket itself."""
            path = unquote(urlsplit(self.path).path)
            rest = path.removeprefix(f"/{BUCKET}")
            return rest.removeprefix("/") or None

        def body(self):
            """The body of the request."""
            return self.rfile.read(int(self.headers.get("Content-Length") or 0))

        def do_PUT(self):
            data = self.body()
            self.answer(store.create(self.key(), data) if self.headers.get("If-None-Match") == "*" else 400)

        def do_GET(self):
            key = self.key()
            if key is None:
                query = parse_qs(urlsplit(self.path).query)
                prefix = (query.get("prefix") or [""])[0]
                self.answer(200, store.listed(prefix), "application/xml")
                return
            found = store.stored().get(key)
            if found is None:
                self.answer(404)
            else:
                self.answer(200, found)

        def do_DELETE(self):
            store.delete(self.key())
            self.answer(204)

        def answer(self, status, data=b"", kind="application/octet-stream"):
            self.send_response(status)
            self.send_header("Content-Type", kind)
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            if data:
                self.wfile.write(data)

        def log_message(self, *_arguments):
            """Writes nothing: the store's own lines are not the server's."""

    return Handler


class ObjectStoreServer(Server):
    """`ceyx serve` for one case whose storage is `store`, the stand-in object store."""

    def __init__(self, folder, certificates, provider, extra, store):
        super().__init__(folder, certificates, provider, extra)
        self.object_store = store
        text = self.configuration.read_text(encoding="utf-8")
        folder_line = f"[storage]\nfolder = '{self.store}'\n"
        object_lines = f"[storage]\nendpoint = \"{store.endpoint}\"\nbucket = \"{BUCKET}\"\n"
        self.configuration.write_text(text.replace(folder_line, object_lines), encoding="utf-8")

    def environment(self):
        """The environment of the server, with the invented keys of the store."""
        environment = super().environment()
        environment.update(AWS_ACCESS_KEY_ID=ACCESS_KEY, AWS_SECRET_ACCESS_KEY=SECRET_KEY)
        return environment

    def stored(self):
        """Every object of the store, as bytes, by key."""
        return self.object_store.stored()
