"""An OTLP destination of the tests over HTTPS, and what it received: the calls of the three
signals (ADM-6.8), their protobuf bodies read by field number, as the published messages of
OpenTelemetry number them, without a library."""
import contextlib
import ssl
import struct
import threading
from dataclasses import dataclass
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from conformance.security.pki import HOST

VARINT, FIXED_64, BYTES, FIXED_32 = 0, 1, 2, 5
CUMULATIVE = 2


def varint(data, at):
    """The variable-length integer of `data` at `at`, and where it ends."""
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 0x7F) << shift
        if byte < 0x80:
            return value, at
        shift += 7


def fields(data):
    """The values of the protobuf message `data`, in order, by the number of their field."""
    found = {}
    at = 0
    while at < len(data):
        tag, at = varint(data, at)
        kind = tag & 7
        if kind == VARINT:
            value, at = varint(data, at)
        else:
            size = {FIXED_64: 8, FIXED_32: 4}.get(kind)
            if size is None:
                size, at = varint(data, at)
            value, at = data[at:at + size], at + size
        found.setdefault(tag >> 3, []).append(value)
    return found


def first(message, number, default=b""):
    """The first value of the field `number` of `message`."""
    return message.get(number, [default])[0]


def attributes(values):
    """The attributes `values`, by their name: a text, or an integer."""
    read = {}
    for value in values:
        pair = fields(value)
        content = fields(first(pair, 2))
        read[first(pair, 1).decode()] = first(content, 1).decode() if 1 in content else first(content, 3, None)
    return read


def integer(data):
    """The 64 fixed bits `data` as an integer."""
    return struct.unpack("<q", data)[0]


def real(data):
    """The 64 fixed bits `data` as a number."""
    return struct.unpack("<d", data)[0]


def packed(data, form):
    """The packed values of 8 bytes of `data`, each of the form `form`."""
    return list(struct.unpack(f"<{len(data) // 8}{form}", data))


@dataclass
class Metric:
    """A metric of one call: its name, its type, and the value of each set of labels."""

    name: str
    type: str
    points: dict


@dataclass
class Span:
    """A span received."""

    trace: bytes
    identifier: bytes
    parent: bytes
    name: str
    start: int
    end: int
    attributes: dict
    is_error: bool


def labels_of(values):
    """The labels `values`, in the order of their names."""
    return tuple(sorted(attributes(values).items()))


def number_points(points):
    """The value of each point of `points`, by its labels."""
    read = {}
    for point in map(fields, points):
        value = integer(first(point, 6)) if 6 in point else real(first(point, 4))
        read[labels_of(point.get(7, []))] = value
    return read


def histogram_points(points):
    """The count, the sum, the counts of the buckets and the bounds of each point, by its labels."""
    return {
        labels_of(point.get(9, [])): {
            "count": integer(first(point, 4)),
            "sum": real(first(point, 5)),
            "buckets": packed(first(point, 6), "Q"),
            "bounds": packed(first(point, 7), "d"),
        }
        for point in map(fields, points)
    }


def metric_of(data):
    """The [`Metric`] of the message `data`."""
    message = fields(data)
    name = first(message, 1).decode()
    if 5 in message:
        return Metric(name, "gauge", number_points(fields(first(message, 5)).get(1, [])))
    number, kind = (7, "counter") if 7 in message else (9, "histogram")
    content = fields(first(message, number))
    if first(content, 2, None) != CUMULATIVE:
        raise AssertionError(f"{name} is not cumulative")
    if kind == "counter" and first(content, 3, 0) != 1:
        raise AssertionError(f"{name} is not a counter")
    points = content.get(1, [])
    return Metric(name, kind, number_points(points) if kind == "counter" else histogram_points(points))


def items_of(body):
    """The resource attributes, the scopes and the items of the call `body` of any signal."""
    resource, scopes, items = {}, set(), []
    for of_resource in map(fields, fields(body).get(1, [])):
        resource.update(attributes(fields(first(of_resource, 1)).get(1, [])))
        for of_scope in map(fields, of_resource.get(2, [])):
            scopes.add(first(fields(first(of_scope, 1)), 1).decode())
            items.extend(of_scope.get(2, []))
    return resource, scopes, items


def span_of(data):
    """The [`Span`] of the message `data`."""
    message = fields(data)
    return Span(
        first(message, 1), first(message, 2), first(message, 4), first(message, 5).decode(),
        integer(first(message, 7)), integer(first(message, 8)), attributes(message.get(9, [])),
        first(fields(first(message, 15)), 3, 0) == 2,
    )


class Receiver:
    """The destination, on a free port of `localhost` with `certificates`. One that is `silent`
    takes every call and never answers."""

    def __init__(self, certificates, silent=False):
        self.calls = []
        self.silent = silent
        self.closing = threading.Event()
        self.lock = threading.Lock()
        self.server = ThreadingHTTPServer(("127.0.0.1", 0), handler_for(self))
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(str(certificates.certificate), str(certificates.key))
        self.server.socket = context.wrap_socket(self.server.socket, server_side=True)
        self.address = f"https://{HOST}:{self.server.server_address[1]}"
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *_details):
        self.closing.set()
        self.server.shutdown()
        self.server.server_close()

    def configuration(self, *signals):
        """The table `observability` that sends `signals` here."""
        return "\n[observability]\n" + "".join(f'{signal} = "{self.address}"\n' for signal in signals)

    def bodies(self, signal):
        """The bodies of the calls of `signal`, in order."""
        with self.lock:
            return [body for path, _, body in self.calls if path == f"/v1/{signal}"]

    def senders(self):
        """The resource attributes and the scopes of every call."""
        with self.lock:
            read = [items_of(body)[:2] for _, _, body in self.calls]
        return [resource for resource, _ in read], set().union(*(scopes for _, scopes in read))

    def last_metrics(self):
        """The metrics of the last call, by name."""
        _, _, items = items_of(self.bodies("metrics")[-1])
        metrics = [metric_of(item) for item in items]
        found = {metric.name: metric for metric in metrics}
        if len(found) != len(metrics):
            raise AssertionError("a metric is sent twice in one call")
        return found

    def spans(self):
        """Every span received."""
        return [span_of(item) for body in self.bodies("traces") for item in items_of(body)[2]]


def handler_for(receiver):
    """The request handler class of `receiver`."""

    class Handler(BaseHTTPRequestHandler):
        """Keeps each call: its path, its header lines and its body."""

        protocol_version = "HTTP/1.1"

        def do_POST(self):
            body = self.rfile.read(int(self.headers.get("Content-Length") or 0))
            with receiver.lock:
                receiver.calls.append((self.path, sorted(name.lower() for name in self.headers), body))
            if receiver.silent:
                receiver.closing.wait()
                return
            with contextlib.suppress(OSError):
                self.send_response(200)
                self.send_header("Content-Length", "0")
                self.end_headers()

        def log_message(self, *_arguments):
            """Writes nothing."""

    return Handler
