"""The metrics and the traces of a whole life of `ceyx serve` (ADM-6.11 to ADM-6.15), received by
an OTLP destination of the test and compared with what the test counted: at the requests it sent,
at the stand-in store and in what the store holds at the end. `crates/ceyx/tests/observed.rs` runs
it on every platform, so its name is not one the cases of the job `security` are found by."""
import contextlib
import json
import re
import tempfile
import threading
import unittest
from collections import Counter
from pathlib import Path

from conformance.security.case import SESSION_COOKIE, Attempt
from conformance.security.isolation import EventStream
from conformance.security.leaks import forms_of
from conformance.security.library import (
    ADMINISTRATORS_GROUP,
    KeptConnection,
    LibraryCase,
    Person,
    request_document,
    with_people,
)
from conformance.security.object_store import ACCESS_KEY, SECRET_KEY, ObjectStore, ObjectStoreServer
from conformance.security.otlp import Receiver
from conformance.security.pki import Certificates
from conformance.security.provider import Provider
from conformance.security.server import CLIENT_SECRET, SESSION_KEY

ADMINISTRATION = Path(__file__).resolve().parents[2] / "spec" / "behavior" / "administration.md"
METRIC_ROW = re.compile(r"\| `(ceyx_\w+)` \| (\w+) \| (.*) \| (\d+)\.(\d+)\.(\d+) \|")
LABEL = re.compile(r"`(door|route|outcome|operation|work|signal|class|decision)`")
SECONDS_BOUNDS = [0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1, 2.5, 5, 10, 30, 60]
WORKS = ("snapshots", "day_close", "cleaning", "verification")
REQUESTS_PER_MINUTE = 60
SETTINGS = ("\n[sign_in]\nstarts_per_address = 1000\n\n"
            f"[limits]\nrequests_per_minute = {REQUESTS_PER_MINUTE}\n")
FOLDER_NAME = "Invented folder that must not leave"
DASHBOARD_NAME = "Invented dashboard that must not leave"
TURNS_WITHIN_SECONDS = 90
STOP_WITHIN_SECONDS = 60
# The routes the test asks, as CON-27 writes them.
ROUTES = [(method, re.compile(pattern), route) for method, pattern, route in (
    ("GET", r"/readyz", "/readyz"),
    ("GET", r"/signin", "/signin"),
    ("GET", r"/signin/return", "/signin/return"),
    ("GET", r"/api/v1/events", "/api/v1/events"),
    ("GET", r"/api/v1/folders", "/api/v1/folders"),
    ("GET", r"/api/v1/folders/[^/]+", "/api/v1/folders/{folder}"),
    ("POST", r"/api/v1/folders", "/api/v1/folders"),
    ("POST", r"/api/v1/entries", "/api/v1/entries"),
    ("GET", r"/library", "/"),
)]


def published(version):
    """The metrics the table of ADM-6.11 publishes up to `version`: their type and labels."""
    rows = METRIC_ROW.findall(ADMINISTRATION.read_text(encoding="utf-8"))
    return {
        name: (kind, set(LABEL.findall(re.sub(r"\([^)]*\)", "", labels))))
        for name, kind, labels, *since in rows
        if tuple(map(int, since)) <= version
    }


def labels(**values):
    """The labels `values`, as a point of a metric is found by."""
    return tuple(sorted(values.items()))


def counts(counter, *names):
    """The points of a counter whose labels are `names`, from `counter`."""
    return {labels(**dict(zip(names, values))): count for values, count in counter.items()}


class CountedStore(ObjectStore):
    """The stand-in store, which keeps every request it answered, and gives the second step of the
    verification to another writer: the one conflict of the test."""

    CONTESTED = "work/verification/"

    def __init__(self, certificates):
        super().__init__(certificates)
        self.requests = []

    def note(self, operation, key):
        """Keeps one request."""
        with self.lock:
            self.requests.append((operation, key))

    def create(self, key, body):
        self.note("create", key)
        if key.startswith(self.CONTESTED) and any(held.startswith(self.CONTESTED) for held in self.stored()):
            document = json.loads(body)
            writer = document["write_id"]
            other = writer[:-1] + ("0" if writer[-1] != "0" else "1")
            super().create(key, body.replace(writer.encode(), other.encode()))
        return super().create(key, body)

    def delete(self, key):
        self.note("delete", key)
        super().delete(key)

    def listed(self, prefix):
        self.note("list", prefix)
        return super().listed(prefix)

    def read(self, key):
        self.note("read", key)
        return super().read(key)

    def since_the_start(self):
        """How many requests of each operation came once the server was registered, the last step
        of a start that asks the store (ADM-7.13)."""
        with self.lock:
            registered = max(at for at, (_, key) in enumerate(self.requests) if key.startswith("registry/"))
            return Counter(operation for operation, _ in self.requests[registered + 1:])

    def steps(self, prefix):
        """The steps held under `prefix`."""
        found = (body for key, body in self.stored().items() if key.startswith(prefix))
        return [json.loads(body) for body in found]


class CountedServer(KeptConnection, ObjectStoreServer):
    """`ceyx serve` over the stand-in store, which counts every request as ADM-6.11 does."""

    def __init__(self, *arguments):
        self.kept = threading.local()
        self.counted = Counter()
        self.identifiers = {}
        super().__init__(*arguments)

    def request(self, method, target, headers=None, body=None, keep=True):
        answer = super().request(method, target, headers, body, keep)
        self.count(method, target, answer)
        return answer

    def count(self, method, target, answer):
        """Counts `answer` under its route and its outcome."""
        path = target.split("?")[0]
        route = next((f"{method} {route}" for asked, pattern, route in ROUTES
                      if asked == method and pattern.fullmatch(path)), None)
        if route is None:
            route = method if method in ("GET", "PUT") else "other"
        outcome = "ok"
        if answer.status >= 400 and answer.body:
            outcome = json.loads(answer.body)["class"]
        self.counted["web", route, outcome] += 1
        self.identifiers[answer.header("Ceyx-Request-Id")] = (route, outcome)


class ObservedLife(unittest.TestCase):
    """One life of a server: sign-ins, acts, an import, the turns of maintenance and a stop."""

    def setUp(self):
        self.stack = contextlib.ExitStack()
        self.addCleanup(self.stack.close)
        folder = self.stack.enter_context(tempfile.TemporaryDirectory())
        certificates = Certificates(folder)
        self.provider = self.stack.enter_context(Provider(certificates))
        self.store = self.stack.enter_context(CountedStore(certificates))
        self.receiver = self.stack.enter_context(Receiver(certificates))
        extra = SETTINGS + self.receiver.configuration("logs", "traces", "metrics")
        self.server = with_people(CountedServer(f"{folder}/server", certificates, self.provider, extra, self.store))

    def person(self, name):
        """The administrator `name`, who just signed in."""
        attempt = Attempt(self.server.navigate("/signin"))
        token = self.provider.id_token(attempt.nonce, sub=f"invented-{name}", name=f"Invented {name}",
                                       sid=f"invented-session-{name}", groups=[ADMINISTRATORS_GROUP])
        self.provider.token_answer = lambda _request: (200, self.provider.tokens(token))
        query = {"code": self.provider.keep(f"code-{attempt.state[:8]}"), "state": attempt.state}
        answer = self.server.navigate(self.server.return_address(query), attempt.cookies)
        return Person(name, [ADMINISTRATORS_GROUP], self.server, {SESSION_COOKIE: answer.cookies()[SESSION_COOKIE]})

    def live(self):
        """The life, up to its stop; the lines its event stream received."""
        LibraryCase.wait_for(self.is_ready, "ready", TURNS_WITHIN_SECONDS)
        ana, noisy = self.person("ana"), self.person("noisy")
        refused = self.server.navigate(self.server.return_address({"code": "invented", "state": "invented"}))
        self.assertFalse(refused.cookies().get(SESSION_COOKIE))
        folder = LibraryCase.document(ana.post("/folders", request_document("create_folder", name=FOLDER_NAME)), 201)
        self.assertEqual(ana.import_dashboard(DASHBOARD_NAME, folder["id"]).status, 201)
        self.assertEqual(ana.post("/entries?way=import", b"no archive", "application/zip").status, 400)
        self.assertEqual(ana.get(f"/folders/{folder['id']}").status, 200)
        self.assertEqual(self.server.api("GET", "/api/v1/folders").status, 401)
        self.server.request("GET", "/library")
        self.assertEqual(self.server.api("GET", "/api/v1/nothing").status, 404)
        self.server.request("BREW", "/")
        while noisy.get("/folders").status != 429:
            pass
        stream = EventStream(ana)
        self.assertEqual(stream.response.status, 200)
        self.server.counted["web", "GET /api/v1/events", "ok"] += 1
        self.server.identifiers[stream.response.getheader("Ceyx-Request-Id")] = ("GET /api/v1/events", "ok")
        LibraryCase.wait_for(self.turns_taken, "the turns", TURNS_WITHIN_SECONDS)
        self.server.ask_to_stop()
        self.assertEqual(self.server.process.wait(STOP_WITHIN_SECONDS), 0, self.server.printed())
        stream.thread.join(STOP_WITHIN_SECONDS)
        return stream.lines

    def is_ready(self):
        """Whether the server answers that it is ready."""
        with contextlib.suppress(OSError):
            return self.server.request("GET", "/readyz").status == 200
        return False

    def turns_taken(self):
        """Whether each work has its turn: the verification, the last one, ended."""
        return len(self.store.steps("work/verification/")) == 2

    def expected_metrics(self):
        """The points of each metric the test can count."""
        counted = self.server.counted
        by_route = Counter()
        for (door, route, _), count in counted.items():
            by_route[door, route] += count
        refused = {outcome: count for (_, route, outcome), count in counted.items()
                   if route == "GET /api/v1/folders" and outcome == "too_many_requests"}
        steps = [step for key, step in self.store.stored().items() if key.startswith(("folders/", "work/", "entries/"))]
        records = Counter(record["outcome"] for step in self.store.steps("activity/")
                          for record in recorded(step))
        turns = Counter({(work, "ok"): 1 for work in WORKS})
        operations = self.store.since_the_start()
        return {
            "ceyx_requests_total": counts(counted, "door", "route", "outcome"),
            "ceyx_request_duration_seconds": counts(by_route, "door", "route"),
            "ceyx_requests_in_progress": {(): 0},
            "ceyx_sign_ins_total": {labels(outcome="ok"): 2, labels(outcome="not_signed_in"): 1},
            "ceyx_sessions_open": {(): 2},
            "ceyx_storage_requests_total": counts(
                Counter({(operation, "ok"): count for operation, count in operations.items()}),
                "operation", "outcome"),
            "ceyx_storage_request_duration_seconds": counts(
                Counter({(operation,): count for operation, count in operations.items()}), "operation"),
            "ceyx_storage_conflicts_total": {(): 1},
            "ceyx_storage_void_steps_total": {(): sum(b'"kind":"void"' in step for step in steps)},
            "ceyx_index_entries": {(): 1},
            "ceyx_servers_alive": {(): 1},
            # The return refused and the request without a session.
            "ceyx_refusals_without_session_total": {(): 2},
            "ceyx_requests_over_limit_total": {labels(door="web"): refused["too_many_requests"]},
            "ceyx_activity_records_total": counts(
                Counter({(outcome,): count for outcome, count in records.items()}), "outcome"),
            "ceyx_activity_days_closed_total": {(): len(self.store.steps("activity/digests/"))},
            "ceyx_maintenance_turns_total": counts(turns, "work", "outcome"),
            "ceyx_maintenance_turn_duration_seconds": {labels(work=work): 1 for work in WORKS},
            "ceyx_imports_total": {labels(outcome="ok"): 1, labels(outcome="invalid_document"): 1},
            "ceyx_telemetry_dropped_total": {labels(signal=signal): 0 for signal in ("logs", "traces", "metrics")},
        }

    def assert_metrics(self):
        """Every metric of the table and no other, each with its type, its labels and its value."""
        table = published((0, 4, 0))
        found = self.receiver.last_metrics()
        self.assertEqual(set(found), set(table))
        for name, (kind, names) in table.items():
            self.assertEqual(found[name].type, kind, name)
            for point in found[name].points:
                self.assertEqual({label for label, _ in point}, names, name)
        for name, points in self.expected_metrics().items():
            values = found[name].points
            if found[name].type == "histogram":
                for point in values.values():
                    self.assertEqual(point["bounds"], SECONDS_BOUNDS, name)
                    self.assertEqual(sum(point["buckets"]), point["count"], name)
                values = {of: point["count"] for of, point in values.items()}
            self.assertEqual(values, points, name)
        self.assertGreater(found["ceyx_index_memory_bytes"].points[()], 0)
        age = found["ceyx_feeds_round_age_seconds"].points[()]
        self.assertTrue(0 <= age < STOP_WITHIN_SECONDS, age)

    def assert_spans(self):
        """One span per request, and under it one for each call made for it."""
        spans = self.receiver.spans()
        requests = [span for span in spans if not span.parent]
        calls = [span for span in spans if span.parent]
        self.assertEqual(
            {span.attributes["ceyx.request_id"]: (span.name, span.attributes["ceyx.outcome"]) for span in requests},
            self.server.identifiers)
        self.assertEqual(len(requests), sum(self.server.counted.values()))
        by_identifier = {(span.trace, span.identifier): span for span in requests}
        self.assertEqual(len({span.trace for span in requests}), len(requests))
        for span in requests:
            self.assertEqual(set(span.attributes), {"ceyx.request_id", "ceyx.door", "ceyx.outcome"})
            self.assertEqual(span.attributes["ceyx.door"], "web")
        for span in spans:
            self.assertEqual(span.is_error, span.attributes["ceyx.outcome"] != "ok", span)
            self.assertLessEqual(span.start, span.end)
        made = {}
        for span in calls:
            parent = by_identifier[span.trace, span.parent]
            self.assertLessEqual(parent.start, span.start)
            self.assertEqual(set(span.attributes), {"ceyx.outcome"})
            made.setdefault(parent.name, Counter())[span.name] += 1
        self.assertLessEqual({name for of in made.values() for name in of},
                             {"storage read", "storage create", "storage list", "storage delete"})
        self.assertGreater(made["POST /api/v1/entries"]["storage create"], 0)
        self.assertGreater(made["GET /signin/return"]["storage create"], 0)
        self.assertNotIn("GET /readyz", made)

    def assert_nothing_secret(self):
        """No token, ticket, address, name or value in the bytes received (ADM-6.3)."""
        entries = [key.split("/")[1] for key in self.store.stored() if key.startswith(("entries/", "sessions/"))]
        secrets = {form for secret in (*self.provider.issued, CLIENT_SECRET, SESSION_KEY, ACCESS_KEY, SECRET_KEY)
                   for form in forms_of(secret)}
        names = {FOLDER_NAME, DASHBOARD_NAME, "Invented ana", "invented-ana", "invented-session", "invented",
                 ADMINISTRATORS_GROUP, "127.0.0.1", "::1", "localhost", self.provider.issuer, "@", *entries}
        for path, _, body in self.receiver.calls:
            for text in sorted(secrets | names):
                self.assertNotIn(text.encode(), body, path)

    def test_adm_6_11_adm_6_15_adm_6_3_what_a_whole_life_sends(self):
        self.server.launch()
        self.addCleanup(self.server.__exit__, None, None, None)
        lines = self.live()
        self.assert_metrics()
        self.assert_spans()
        self.assert_nothing_secret()
        resources, scopes = self.receiver.senders()
        for resource in resources:
            self.assertEqual(resource, {"service.name": "ceyx", "service.version": "0.4.0"})
        self.assertEqual(scopes, {"ceyx"})
        for path, headers, _ in self.receiver.calls:
            self.assertIn(path, ("/v1/logs", "/v1/traces", "/v1/metrics"))
            self.assertEqual(headers, ["content-length", "content-type", "host"])
        self.assertEqual(lines[-1], ": closing\n")


def recorded(step):
    """The activity records of the step `step` of a chain."""
    body = step.get("body") or {}
    return [record for record in body.get("records", []) if "outcome" in record]


if __name__ == "__main__":
    unittest.main()
