"""The servers of the check `upgrade`: the last release and the version under test, each with the
configuration its version reads (ADM-11.3), on the one store of the run, and the people who sign
in on them. The builds are those of `build.py`, in the folder `CEYX_UPGRADE` names."""
import contextlib
import json
import os
import re
import subprocess
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

from conformance.security.case import SESSION_COOKIE, Attempt
from conformance.security.library import ADMINISTRATORS_GROUP, Person, group, roles_table
from conformance.security.object_store import ObjectStoreServer
from conformance.security.pki import Certificates
from conformance.security.provider import Provider
from conformance.security.server import BINARY_VARIABLE
from conformance.upgrade.documents import numbers
from conformance.upgrade.store import SeaweedStore

ROOT = Path(__file__).resolve().parents[2]
FOLDER_VARIABLE = "CEYX_UPGRADE"
BUILDS = Path(os.environ.get(FOLDER_VARIABLE, ROOT / "target" / "upgrade"))
# The keys 0.3.0 adds, which an older version refuses (CFG-1.2).
KEYS_OF_0_3_0 = re.compile(r"^(signing|shareable_groups) = .*\n", re.MULTILINE)
VERSION_0_3_0 = (0, 3, 0)
VERSION_0_4_0 = (0, 4, 0)
# The keys that left in 0.4.0, as the version before writes them (REL-3.9): the pattern of what
# 0.4.0 writes, and what an older version writes in its place.
BEFORE_0_4_0 = (
    (re.compile(r"^listen_port = (\d+)$", re.MULTILINE), r'listen = "127.0.0.1:\1"'),
    (re.compile(r'^\[\[identity\.issuers\]\]\nid = "people"$', re.MULTILINE), "[identity]"),
    (re.compile(r"^\[accipiter\]\naddress = ", re.MULTILINE), "[accipiter]\nresource = "),
)
ROLES = re.compile(r"^\[roles\]\n(?:.+\n)*", re.MULTILINE)
# STO-12.8: a change on one server is seen on the others within this time.
SEEN_WITHIN_SECONDS = 5
LOOK_SECONDS = 0.1
STOP_WITHIN_SECONDS = 30


class Build:
    """One of the two builds, `last` or `current`."""

    def __init__(self, name):
        self.folder = BUILDS / name
        self.executable = self.folder / "ceyx"
        self.version = (self.folder / "version.txt").read_text(encoding="utf-8").strip()

    def hashed_files(self):
        """The hashed files of the browser application, their bytes by name (ADM-8.7), without
        their compressed forms."""
        return {
            path.name: path.read_bytes()
            for path in sorted((self.folder / "browser" / "assets").iterdir())
            if path.suffix not in (".br", ".gz")
        }


class VersionServer(ObjectStoreServer):
    """`ceyx serve` of `build` over the store of the run."""

    def __init__(self, folder, certificates, provider, store, build):
        super().__init__(folder, certificates, provider, "", store)
        self.build = build
        text = ROLES.sub(lambda _found: roles_table(), self.configuration.read_text(encoding="utf-8"))
        if numbers(build.version) < VERSION_0_4_0:
            for written, before in BEFORE_0_4_0:
                text = written.sub(before, text)
        if numbers(build.version) < VERSION_0_3_0:
            text = KEYS_OF_0_3_0.sub("", text)
        self.configuration.write_text(text, encoding="utf-8")

    def __enter__(self):
        with mock.patch.dict(os.environ, {BINARY_VARIABLE: str(self.build.executable)}):
            return super().__enter__()

    def stop_in_order(self):
        """Asks the server to stop (ADM-8.6) and answers its exit code."""
        self.process.terminate()
        return self.process.wait(STOP_WITHIN_SECONDS)

    def command(self, *words):
        """Runs `ceyx <words>` of this build on this configuration: its exit code and output."""
        finished = subprocess.run(
            [str(self.build.executable), *words, "--config", str(self.configuration)],
            env=self.environment(), capture_output=True, text=True, check=False,
        )
        return finished.returncode, finished.stdout + finished.stderr


class UpgradeCase(unittest.TestCase):
    """A store of its own for the class, with the last release serving on it."""

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.stack = contextlib.ExitStack()
        cls.addClassCleanup(cls.stack.close)
        cls.folder = cls.stack.enter_context(tempfile.TemporaryDirectory())
        cls.certificates = Certificates(cls.folder)
        cls.provider = cls.stack.enter_context(Provider(cls.certificates))
        cls.store = cls.stack.enter_context(SeaweedStore(f"{cls.folder}/store", cls.certificates))
        cls.last = cls.started(Build("last"))

    @classmethod
    def configured(cls, build):
        """The server of `build`, not started."""
        folder = f"{cls.folder}/{build.folder.name}"
        return VersionServer(folder, cls.certificates, cls.provider, cls.store, build)

    @classmethod
    def started(cls, build):
        """The server of `build`, ready, until the class ends."""
        return cls.stack.enter_context(cls.configured(build))

    @classmethod
    def begin(cls, server):
        """A sign-in started on `server`."""
        return Attempt(server.navigate("/signin"))

    @classmethod
    def finish(cls, server, attempt, name, *groups):
        """The return of `attempt` to `server`, which signs `name` of `groups` in."""
        token = cls.provider.id_token(
            attempt.nonce, sub=f"invented-{name}", name=f"Invented {name}", sid=f"invented-session-{name}",
            groups=list(groups) or [group("north", "readers")],
        )
        cls.provider.token_answer = lambda _request: (200, cls.provider.tokens(token))
        query = {"code": cls.provider.keep(f"code-{attempt.state[:8]}"), "state": attempt.state}
        answer = server.navigate(server.return_address(query), attempt.cookies)
        session = answer.cookies().get(SESSION_COOKIE)
        if not session:
            raise AssertionError(f"{name} did not sign in on {server.build.version}: {answer.status}")
        return Person(name, groups, server, {SESSION_COOKIE: session})

    @classmethod
    def sign_in(cls, server, name, *groups):
        """The person `name` of `groups`, signed in on `server`."""
        return cls.finish(server, cls.begin(server), name, *groups)

    @classmethod
    def administrator(cls, server):
        """The administrator, signed in on `server`."""
        return cls.sign_in(server, "administrator", ADMINISTRATORS_GROUP)

    @staticmethod
    def theme_of(person, server):
        """The theme of the preferences of `person` as `server` reads them."""
        answer = person.get("/me", server)
        if answer.status != 200:
            raise AssertionError(f"GET /me on {server.build.version}: {answer.status} {answer.body[:300]!r}")
        return json.loads(answer.body)["preferences"].get("theme")

    @staticmethod
    def change_theme(person, server, theme):
        """`PATCH /me` of `person` on `server`: the preference `theme` (CON-46)."""
        read = person.get("/me", server)
        document = json.loads(read.body)
        document["preferences"]["theme"] = theme
        change = {"contract": "ceyx.person_change", "contract_version": "1.0.0",
                  "on": int(read.header("ETag").strip('"')), "person": document}
        answer = server.api("PATCH", "/api/v1/me", person.cookies, {"Content-Type": "application/json"},
                            json.dumps(change).encode("utf-8"))
        if answer.status != 200:
            raise AssertionError(f"PATCH /me on {server.build.version}: {answer.status} {answer.body[:300]!r}")

    def assert_seen(self, holds, what):
        """`holds()` becomes true within the time of STO-12.8."""
        deadline = time.monotonic() + SEEN_WITHIN_SECONDS
        while not holds():
            self.assertLess(time.monotonic(), deadline, f"{what} was not seen in {SEEN_WITHIN_SECONDS} s")
            time.sleep(LOOK_SECONDS)
