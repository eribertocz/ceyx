"""The frame of the cases of the library, the activity log and Administration (threat-model.md,
"Routes of 0.3.0"): one `ceyx serve` for the class, the invented people of the suite with their
groups, each signed in once, and the requests of the browser application they send.

The people come in two sides that share no group, `north` and `south`: on each a reader, who
views the folder of the side, an author, who edits it, and a lead, who manages it. An
administrator is of neither. The search of SGN-1.3 runs once, over everything the class did.
"""
import contextlib
import http.client
import io
import json
import re
import tempfile
import threading
import time
import unittest
import zipfile
from pathlib import Path

from conformance.security.case import SESSION_COOKIE, Attempt
from conformance.security.leaks import leaks
from conformance.security.pki import HOST, Certificates
from conformance.security.provider import Provider
from conformance.security.server import (
    CLIENT_SECRET,
    READERS_GROUP,
    REQUEST_TIMEOUT_SECONDS,
    Answer,
    Server,
)

ROOT = Path(__file__).resolve().parents[2]
# The example dashboard of one tab, without links or images (TST-1.5).
DASHBOARD = ROOT / "contracts" / "examples" / "ceyx.dashboard" / "sales_2026_shortened.json"
SIDES = ("north", "south")
ADMINISTRATORS_GROUP = "invented-administrators"
ROLES_OF_READERS = f'[roles]\nreaders = ["{READERS_GROUP}"]\n'
LIMITS = "\n[sign_in]\nstarts_per_address = 1000\n\n[limits]\nrequests_per_minute = 10000\n"
READY_WITHIN_SECONDS = 30
LOOK_SECONDS = 0.1
# A kept connection older than this is not used again: the server closes those left alone.
CONNECTION_IDLE_SECONDS = 5
# The identity of a version that no entry has.
ANY_VERSION = f"sha256:{'4' * 64}"
REQUEST_IDENTIFIER = re.compile(rb'"request_id":"[0-9a-f-]{36}"')


def group(side, kind):
    """The group of the people of `kind` of `side`."""
    return f"invented-{side}-{kind}"


def roles_table():
    """The table `roles`: every group of the suite gives one role, and a folder can be shared
    with those of the two sides."""
    readers = ", ".join(f'"{group(side, "readers")}"' for side in SIDES)
    authors = ", ".join(f'"{group(side, kind)}"' for side in SIDES for kind in ("authors", "leads"))
    shareable = ", ".join(f'{{ group = "{group(side, kind)}", name = "Invented {side} {kind}" }}'
                          for side in SIDES for kind in ("readers", "authors", "leads"))
    return (f"[roles]\nreaders = [{readers}]\nauthors = [{authors}]\n"
            f'administrators = ["{ADMINISTRATORS_GROUP}"]\nshareable_groups = [{shareable}]\n')


class KeptConnection:
    """The requests of a server sent over one connection per thread, as a browser does: a case
    asks hundreds. A connection left alone for a while is opened again, never a request sent
    twice."""

    def request(self, method, target, headers=None, body=None, keep=True):
        """Sends one request and returns its [`Answer`], kept unless `keep` is false."""
        now = time.monotonic()
        connection = getattr(self.kept, "connection", None)
        if connection is None or now - self.kept.used > CONNECTION_IDLE_SECONDS:
            self.close_connection()
            connection = http.client.HTTPSConnection(
                HOST, self.port, context=self.context, timeout=REQUEST_TIMEOUT_SECONDS
            )
            self.kept.connection = connection
        self.kept.used = now
        try:
            connection.request(method, target, body=body, headers=headers or {})
            response = connection.getresponse()
            answer = Answer(response.status, response.getheaders(), response.read())
        except (OSError, http.client.HTTPException):
            self.close_connection()
            raise
        if keep:
            self.answers.append(answer)
        return answer

    def close_connection(self):
        """Closes the connection of this thread, if it has one."""
        connection = getattr(self.kept, "connection", None)
        if connection is not None:
            connection.close()
            self.kept.connection = None

    def __exit__(self, *details):
        self.close_connection()
        super().__exit__(*details)


class LibraryServer(KeptConnection, Server):
    """`ceyx serve` of the cases of the library, over a folder."""

    def __init__(self, *arguments, **options):
        self.kept = threading.local()
        super().__init__(*arguments, **options)


def with_people(server):
    """`server`, not started yet, with the roles of the people of the suite in its
    configuration."""
    text = server.configuration.read_text(encoding="utf-8")
    changed = text.replace(ROLES_OF_READERS, roles_table())
    if changed == text:
        raise RuntimeError("the configuration has no table of roles to replace")
    server.configuration.write_text(changed, encoding="utf-8")
    return server


def request_document(request, **fields):
    """The bytes of a `ceyx.library_request`."""
    document = {"contract": "ceyx.library_request", "contract_version": "1.0.0", "request": request}
    return json.dumps({**document, **fields}).encode("utf-8")


def dashboard_named(name, **fields):
    """The bytes of the example dashboard with the name `name` and the members `fields`."""
    document = json.loads(DASHBOARD.read_text(encoding="utf-8"))
    document.update(fields, name=name)
    return json.dumps(document).encode("utf-8")


def empty_dashboard(name):
    """The bytes of a dashboard of one empty tab: it names nothing of a model, so whoever may publish
    it does, whatever their catalog has."""
    document = json.loads(DASHBOARD.read_text(encoding="utf-8"))
    for member in ("filters", "choices", "interactions", "views"):
        document.pop(member, None)
    document.update(name=name, panels=[])
    for tab in document["tabs"]:
        tab.pop("placements", None)
    return json.dumps(document).encode("utf-8")


def import_file(members, compression=zipfile.ZIP_DEFLATED):
    """A ZIP of `members`, their bytes by name."""
    file = io.BytesIO()
    with zipfile.ZipFile(file, "w", compression) as archive:
        for name, data in members.items():
            archive.writestr(name, data)
    return file.getvalue()


def without_request_identifier(answer):
    """What an answer says to who asked: its status, its header lines but the date and the
    request identifier, and its body without that identifier (CON-13.4)."""
    changing = {"date", "ceyx-request-id"}
    headers = sorted((name.lower(), value) for name, value in answer.headers if name.lower() not in changing)
    return answer.status, headers, REQUEST_IDENTIFIER.sub(b'"request_id":""', answer.body)


class Person:
    """A signed-in person of the suite: their session on each server of the store."""

    def __init__(self, name, groups, server, cookies):
        self.name = name
        self.groups = groups
        self.server = server
        self.cookies = cookies

    def get(self, path, server=None, mark="auto"):
        """`GET /api/v1<path>`."""
        return (server or self.server).api("GET", f"/api/v1{path}", self.cookies, {"Ceyx-Request": mark})

    def post(self, path, body=b"", kind="application/json", server=None, **headers):
        """`POST /api/v1<path>` with `body`, and the header lines `headers`."""
        extra = {"Content-Type": kind, **{name.replace("_", "-"): value for name, value in headers.items()}}
        return (server or self.server).api("POST", f"/api/v1{path}", self.cookies, extra, body)

    def act(self, item, request, server=None, **fields):
        """The act `request` on `item`, the document of a folder or an entry, on its state."""
        kind = "entries" if item["contract"] == "ceyx.entry" else "folders"
        fields.setdefault("on", item["identity"])
        return self.post(f"/{kind}/{item['id']}/acts", request_document(request, **fields), server=server)

    def search(self, text, **fields):
        """`POST /search` of `text`."""
        return self.post("/search", request_document("search", text=text, **fields))

    def publish(self, entry, server=None, **fields):
        """`publish` of the draft of `entry`, its document, on its state."""
        fields.setdefault("draft", entry.get("draft", {}).get("identity", ANY_VERSION))
        return self.act(entry, "publish", server, **fields)

    def check(self, entry, version):
        """`POST /entries/{entry}/check` of `version`, whole."""
        return self.post(f"/entries/{entry['id']}/check", request_document("check", version=version))

    def import_dashboard(self, name, folder=None, dashboard=None):
        """The import of the example dashboard, or of the bytes `dashboard`, as `name` into `folder`,
        or the personal one."""
        where = f"&folder={folder}" if folder else ""
        file = import_file({"dashboard.json": dashboard or dashboard_named(name)})
        return self.post(f"/entries?way=import{where}", file, "application/zip")


class LibraryCase(unittest.TestCase):
    """Cases that share one server, its people and what `make_world` writes."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.stack = contextlib.ExitStack()
        cls.addClassCleanup(cls.stack.close)
        cls.folder = cls.stack.enter_context(tempfile.TemporaryDirectory())
        cls.certificates = Certificates(cls.folder)
        cls.provider = cls.stack.enter_context(Provider(cls.certificates))
        cls.servers = []
        cls.server = cls.start_server("server")
        cls.people = {}
        cls.make_world()

    @classmethod
    def tearDownClass(cls):
        super().tearDownClass()
        for server in cls.servers:
            found = leaks(server, cls.provider, [CLIENT_SECRET])
            if found:
                raise AssertionError(f"a token left the server (SGN-1.3): {found}")

    @classmethod
    def start_server(cls, name, store=None):
        """Starts `ceyx serve` in the folder `name`, on the folder `store` when given."""
        server = with_people(LibraryServer(f"{cls.folder}/{name}", cls.certificates, cls.provider, LIMITS, store=store))
        return cls.started(server)

    @classmethod
    def started(cls, server):
        """`server` running until the class ends."""
        cls.servers.append(server)
        return cls.stack.enter_context(server)

    @classmethod
    def make_world(cls):
        """What the cases of the class find written; nothing by default."""

    @classmethod
    def person(cls, name, *groups, server=None):
        """The person `name` of `groups`, signed in once per class."""
        if name not in cls.people:
            server = server or cls.server
            attempt = Attempt(server.navigate("/signin"))
            token = cls.provider.id_token(attempt.nonce, sub=f"invented-{name}", name=f"Invented {name}",
                                          groups=list(groups), sid=f"invented-session-{name}")
            cls.provider.token_answer = lambda _request: (200, cls.provider.tokens(token))
            query = {"code": cls.provider.keep(f"code-{attempt.state[:8]}"), "state": attempt.state}
            answer = server.navigate(server.return_address(query), attempt.cookies)
            session = answer.cookies().get(SESSION_COOKIE)
            if not session:
                raise AssertionError(f"{name} did not sign in: {answer.status}")
            cls.people[name] = Person(name, groups, server, {SESSION_COOKIE: session})
            cls.wait_for(lambda: cls.people[name].get("/folders").status == 200, "the index")
        return cls.people[name]

    @classmethod
    def reader(cls, side):
        """The reader of `side`."""
        return cls.person(f"reader-{side}", group(side, "readers"))

    @classmethod
    def author(cls, side):
        """The author of `side`, who edits its folder."""
        return cls.person(f"author-{side}", group(side, "authors"))

    @classmethod
    def lead(cls, side):
        """The lead of `side`, who manages its folder."""
        return cls.person(f"lead-{side}", group(side, "leads"))

    @classmethod
    def administrator(cls):
        """The administrator."""
        return cls.person("administrator", ADMINISTRATORS_GROUP)

    @staticmethod
    def wait_for(holds, what, seconds=READY_WITHIN_SECONDS):
        """Waits until `holds()` is true."""
        deadline = time.monotonic() + seconds
        while not holds():
            if time.monotonic() > deadline:
                raise AssertionError(f"{what} did not come in {seconds} seconds")
            time.sleep(LOOK_SECONDS)

    @staticmethod
    def document(answer, status=200):
        """The document of `answer`, whose status must be `status`."""
        if answer.status != status:
            raise AssertionError(f"{answer.status} instead of {status}: {answer.body[:400]!r}")
        return json.loads(answer.body)

    @classmethod
    def new_folder(cls, person, name, parent=None):
        """The folder `name` created by `person`, at the top or in `parent`."""
        fields = {"parent": parent} if parent else {}
        body = request_document("create_folder", name=name, **fields)
        return cls.document(person.post("/folders", body), 201)

    @classmethod
    def side_folder(cls, side, name=None):
        """A folder at the top that only the people of `side` hold, as the administrator reads
        it: its readers view it, its authors edit it and its leads manage it."""
        administrator = cls.administrator()
        folder = cls.new_folder(administrator, name or f"Folder of {side}")
        grants = [{"group": group(side, kind), "level": level}
                  for kind, level in (("readers", "view"), ("authors", "edit"), ("leads", "manage"))]
        return cls.document(administrator.act(folder, "set_grants", grants=grants))

    def assert_refused(self, answer, code):
        """`answer` is the refusal `code`."""
        self.assertGreaterEqual(answer.status, 400, answer.body[:400])
        self.assertEqual(json.loads(answer.body)["code"], code)
