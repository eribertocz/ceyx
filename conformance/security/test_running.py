"""Delivery test cases 15, 16, 16b, 20 and 21 (REL-4) on the running program: `ceyx probe`, a backup
made beside the server, every line of a whole life of `ceyx serve` and of starts that fail, and a
life with every folder but that of the store read only."""
import json
import os
import socket
import ssl
import subprocess
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from conformance.security.case import SESSION_COOKIE, SecurityCase
from conformance.security.library import dashboard_named, import_file, request_document
from conformance.security.server import (
    BINARY_VARIABLE,
    CLIENT_SECRET,
    READERS_GROUP,
    SESSION_KEY,
    SIGNING_KEY,
    Server,
    record_of,
)

COMMAND_WITHIN_SECONDS = 60
PROBE_WITHIN_SECONDS = 5
STARTED = ["ok configuration", "ok secrets", "ok storage.folder", "ok storage.proof", "ok storage.layout",
           "ok identity.discovery", "ok server.register", "ok server.listen"]
AUTHORS = f'[roles]\nadministrators = ["{READERS_GROUP}"]\n'
READERS = f'[roles]\nreaders = ["{READERS_GROUP}"]\n'
ARCHIVE = "ceyx-backup.zip"
NO_ACCIPITER = "FAIL accipiter.ready CYX_ADM_NEIGHBOR_UNAVAILABLE /accipiter/address"


def ceyx(*arguments, environment=None, prefix=()):
    """Runs the program with `arguments` to its end, its standard output and error apart."""
    return subprocess.run(
        [*prefix, os.environ[BINARY_VARIABLE], *map(str, arguments)],
        env=environment, capture_output=True, text=True, check=False, timeout=COMMAND_WITHIN_SECONDS,
    )


def without_secrets(environment):
    """`environment` without the variables that hold the secrets of the server."""
    names = ("TLS_CERTIFICATE", "TLS_KEY", "CLIENT_SECRET", "SIGNING_KEY", "SESSION_KEY_0", "SSL_CERT_FILE")
    return {name: value for name, value in environment.items() if name not in names}


class ReadyNeighbor:
    """Something at a port of `127.0.0.1` that answers `/readyz` with `status`, or takes the
    connection and never answers when it is `None`."""

    def __init__(self, certificates, status):
        if status is None:
            self.socket = socket.create_server(("127.0.0.1", 0))
            self.server = None
        else:
            self.server = ThreadingHTTPServer(("127.0.0.1", 0), self.handler(status))
            context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
            context.load_cert_chain(str(certificates.certificate), str(certificates.key))
            self.server.socket = context.wrap_socket(self.server.socket, server_side=True)
            self.socket = self.server.socket
        self.port = self.socket.getsockname()[1]

    @staticmethod
    def handler(status):
        class Handler(BaseHTTPRequestHandler):
            """Answers `/readyz` alone with the status."""

            def do_GET(self):
                self.send_response(status if self.path == "/readyz" else 404)
                self.send_header("Content-Length", "0")
                self.end_headers()

            def log_message(self, *_arguments):
                """Writes nothing."""

        return Handler

    def __enter__(self):
        if self.server:
            threading.Thread(target=self.server.serve_forever, daemon=True).start()
        return self

    def __exit__(self, *_details):
        if self.server:
            self.server.shutdown()
            self.server.server_close()
        self.socket.close()


class Probe(SecurityCase):
    """`ceyx probe` (REL-4.2)."""

    def assert_probe(self, configuration, line, code):
        """The probe of `configuration`, which finds none of its secrets, prints `line` alone and
        ends with `code` in time."""
        started = time.monotonic()
        finished = ceyx("probe", "--config", configuration, environment=without_secrets(self.server.environment()))
        took = time.monotonic() - started
        self.assertEqual((finished.stdout, finished.stderr, finished.returncode), (f"{line}\n", "", code))
        self.assertLess(took, PROBE_WITHIN_SECONDS)

    def configured(self, name, **keys):
        """The configuration of the case with the keys `keys` of `server`."""
        text = self.server.configuration.read_text(encoding="utf-8")
        lines = [line for line in text.splitlines() if not line.startswith("listen_")]
        at = lines.index("[server]") + 1
        lines[at:at] = [f"{key} = {json.dumps(value)}" for key, value in keys.items()]
        path = self.server.folder / f"{name}.toml"
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        return path

    def test_rel_4_2_case_15_ready_stopping_and_stopped(self):
        self.assert_probe(self.server.configuration, "passed", 0)
        self.server.ask_to_stop()
        self.server.process.wait(COMMAND_WITHIN_SECONDS)
        self.assert_probe(self.server.configuration, "failed", 1)

    def test_rel_4_2_case_15_not_ready_and_an_answer_that_is_not_ready(self):
        for status in (503, 404, 302, 204):
            with self.subTest(status=status), ReadyNeighbor(self.certificates, status) as neighbor:
                self.assert_probe(self.configured("status", listen_port=neighbor.port), "failed", 1)

    def test_rel_4_2_case_15_a_server_that_never_answers_fails_within_5_seconds(self):
        with ReadyNeighbor(self.certificates, None) as neighbor:
            self.assert_probe(self.configured("silent", listen_port=neighbor.port), "failed", 1)

    def test_rel_4_2_every_address_is_asked_at_the_loopback_address(self):
        with ReadyNeighbor(self.certificates, 200) as neighbor:
            path = self.configured("every", listen_address="0.0.0.0", listen_port=neighbor.port)
            self.assert_probe(path, "passed", 0)

    def test_rel_4_2_a_wrong_value_in_any_other_key_changes_nothing(self):
        text = self.server.configuration.read_text(encoding="utf-8")
        path = self.server.folder / "next-start.toml"
        path.write_text(f'{text}\n[session]\nidle = "never"\n[unknown]\nkey = 1\n', encoding="utf-8")
        self.assert_probe(path, "passed", 0)

    def test_adm_2_3_the_check_names_the_accipiter_that_does_not_answer(self):
        text = self.server.configuration.read_text(encoding="utf-8")
        path = self.server.folder / "no-accipiter.toml"
        named = text.replace("[accipiter]\nresource = ", "[accipiter]\naddress = ")
        self.assertNotEqual(named, text)
        path.write_text(named, encoding="utf-8")
        finished = ceyx("check", "--config", path, environment=self.server.environment())
        failures = [line for line in finished.stdout.splitlines() if line.startswith("FAIL")]
        self.assertEqual(failures, [NO_ACCIPITER], finished.stdout)
        self.assertEqual((finished.returncode, finished.stderr), (1, ""), finished.stdout)

    def test_rel_4_2_case_15_no_configuration(self):
        self.assert_probe(self.server.folder / "absent.toml", "failed", 1)
        broken = self.server.folder / "broken.toml"
        broken.write_text("this is = not = toml\n", encoding="utf-8")
        self.assert_probe(broken, "failed", 1)


class Lines(SecurityCase):
    """Every line `ceyx serve` writes is a record of the technical log (REL-4.6, REL-4.7)."""

    def test_rel_4_6_rel_4_7_case_20_a_whole_life_with_a_neighbor_that_fails(self):
        server = self.server
        self.session_of(self.sign_in())
        attempt = self.start()
        self.provider.token_answer = lambda _request: (503, {"error": "temporarily_unavailable"})
        self.assert_refused(self.come_back(attempt))
        for target in ("/healthz", "/readyz", "/api/v1/me", "/no/such/address"):
            server.request("GET", target)
        server.ask_to_stop()
        self.assertEqual(server.process.wait(COMMAND_WITHIN_SECONDS), 0, server.printed())
        records = server.records()
        messages = [record["message"] for record in records]
        self.assertEqual(messages[:len(STARTED)], STARTED)
        self.assertEqual(messages[-1], "passed")
        between = records[len(STARTED):-1]
        self.assertTrue(any(record["level"] != "info" or "code" in record for record in between),
                        f"no record tells of the neighbor that failed: {messages}")
        for record in (*records[:len(STARTED)], records[-1]):
            self.assertEqual((list(record), record["level"]), (["timestamp", "level", "message"], "info"))
        times = [record["timestamp"] for record in records]
        self.assertEqual(times, sorted(times))

    def test_rel_4_7_observability_logs_never_takes_the_lines_of_the_start_and_the_stop(self):
        self.extra_configuration += '\n[observability]\nlogs = "https://collector.invalid"\n'
        server = self.start_server("exported")
        attempt = self.start(server)
        self.provider.token_answer = lambda _request: (503, {"error": "temporarily_unavailable"})
        self.assert_refused(self.come_back(attempt, server))
        server.ask_to_stop()
        self.assertEqual(server.process.wait(COMMAND_WITHIN_SECONDS), 0, server.printed())
        self.assertEqual(server.messages(), [*STARTED, "passed"])

    def failed_start(self, arguments, environment):
        """The messages of a start that fails, its exit code, and nothing on standard error."""
        finished = ceyx("serve", *arguments, environment=environment)
        self.assertEqual(finished.stderr, "")
        records = [record_of(line) for line in finished.stdout.splitlines()]
        for record in records:
            self.assertEqual(list(record), ["timestamp", "level", "message"])
            failed = record["message"].startswith("FAIL ") or record["message"] in ("failed", "not run")
            self.assertEqual(record["level"], "error" if failed else "info", record)
        return [record["message"] for record in records], finished.returncode

    def test_rel_4_7_case_20_starts_that_fail(self):
        environment = self.server.environment()
        running = self.server.configuration
        text = running.read_text(encoding="utf-8")
        refused = (["FAIL arguments CYX_ADM_ARGUMENTS_INVALID", "not run"], 2)
        for arguments in ([], ["--print"], ["--config"], ["--config", running, "--config", running]):
            with self.subTest(arguments=arguments):
                self.assertEqual(self.failed_start(arguments, environment), refused)

        quoted = self.server.folder / "quoted.toml"
        quoted.write_text(f'{text}\n["a\\"b\\\\c"]\nkey = 1\n', encoding="utf-8")
        self.assertEqual(
            self.failed_start(["--config", quoted], environment),
            (['FAIL configuration CYX_ADM_CONFIG_INVALID /a"b\\c', "not run"], 2))

        messages, code = self.failed_start(["--config", running], without_secrets(environment))
        self.assertEqual((messages[0], messages[-1], code), ("ok configuration", "not run", 2))
        self.assertIn("FAIL secrets CYX_ADM_SECRET_UNREADABLE /server/tls_key", messages)

        messages, code = self.failed_start(["--config", running], environment)
        self.assertIn("FAIL storage.folder CYX_STO_FOLDER_IN_USE", messages)
        self.assertEqual((messages[-1], code), ("failed", 1))

        elsewhere = self.server.folder / "elsewhere"
        elsewhere.mkdir()
        port_in_use = self.server.folder / "port.toml"
        port_in_use.write_text(text.replace(str(self.server.store), str(elsewhere)), encoding="utf-8")
        messages, code = self.failed_start(["--config", port_in_use], environment)
        self.assertEqual((messages[-2:], code), (["FAIL server.listen CYX_INTERNAL", "failed"], 1))


class LivedIn(SecurityCase):
    """A server with a person, a folder and a dashboard."""

    kind = Server

    def start_server(self, name="server", keys=None, store=None):
        """The server, whose readers are administrators, so that they write to the library."""
        server = self.prepared(f"{self.case_folder}/{name}", keys, store)
        self.servers.append(server)
        return self.stack.enter_context(server)

    def prepared(self, folder, keys, store):
        """The server of the case, not started."""
        server = self.kind(folder, self.certificates, self.provider, self.extra_configuration, keys, store)
        text = server.configuration.read_text(encoding="utf-8")
        self.assertIn(READERS, text)
        server.configuration.write_text(text.replace(READERS, AUTHORS), encoding="utf-8")
        return server

    def live(self):
        """A person signs in, creates a folder and imports a dashboard into it."""
        cookies = self.session_of(self.sign_in())
        json_body = {"Content-Type": "application/json"}
        body = request_document("create_folder", name="Invented folder")
        folder = self.server.api("POST", "/api/v1/folders", cookies, json_body, body)
        self.assertEqual(folder.status, 201, folder.body)
        where = f"/api/v1/entries?way=import&folder={json.loads(folder.body)['id']}"
        file = import_file({"dashboard.json": dashboard_named("Invented dashboard")})
        entry = self.server.api("POST", where, cookies, {"Content-Type": "application/zip"}, file)
        self.assertEqual(entry.status, 201, entry.body)
        listed = self.server.api("GET", "/api/v1/entries", cookies)
        self.assertIn(b"Invented dashboard", listed.body)
        return cookies

    def passed(self, finished):
        """`finished` ended with every step passed."""
        self.assertEqual((finished.returncode, finished.stderr), (0, ""), finished.stdout)
        self.assertEqual(finished.stdout.splitlines()[-1], "passed")


class Backup(LivedIn):
    """A backup beside a running server, verified and restored (REL-4.3, REL-4.4)."""

    def backed_up(self, folder):
        """The archive of a backup of the server into `folder`, made while it runs."""
        folder.mkdir()
        configuration = self.server.configuration
        self.passed(ceyx("backup", "--config", configuration, "--to", folder, environment=self.server.environment()))
        self.assertEqual([path.name for path in folder.iterdir()], [ARCHIVE])
        return folder / ARCHIVE

    def test_rel_4_3_rel_4_4_case_16_16b_a_backup_beside_the_server(self):
        cookies = self.live()
        folder = Path(self.case_folder) / "backup"
        archive = self.backed_up(folder)
        verified = ceyx("backup", "verify", "--from", folder, environment={})
        self.assertEqual((verified.stdout, verified.returncode), ("ok archive.read\npassed\n", 0))

        held = archive.read_bytes()
        key = "".join(SIGNING_KEY.splitlines()[1:-1])
        private = "".join(self.certificates.key.read_text(encoding="ascii").splitlines()[1:-1])
        secrets = [CLIENT_SECRET, SESSION_KEY, key, private, cookies[SESSION_COOKIE], *self.provider.issued]
        for secret in secrets:
            for form in (secret.encode("ascii"), bytes.fromhex(secret) if secret == SESSION_KEY else b"\0" * 40):
                self.assertNotIn(form, held)

        target = self.prepared(f"{self.case_folder}/target", None, None)
        environment = target.environment()
        self.passed(ceyx("restore", "--config", target.configuration, "--from", folder, "--confirm",
                         environment=environment))
        self.passed(ceyx("storage", "check", "--config", target.configuration, environment=environment))
        again = Path(self.case_folder) / "again"
        again.mkdir()
        self.passed(ceyx("backup", "--config", target.configuration, "--to", again, environment=environment))
        self.assertEqual((again / ARCHIVE).read_bytes(), held)


class ReadOnlyServer(Server):
    """A server that can write in the folder of its store and nowhere else: a mount namespace of its
    own where every file system is read only but that folder, temporary folders included. One that
    cannot be made read only is accepted when the user of the server cannot write in it."""

    def launch(self):
        store = str(self.store)
        script = (
            'set -e; mount --make-rprivate /; mount --bind "$1" "$1"; '
            'awk \'{print $2}\' /proc/self/mounts | sort -u | while read -r at; do '
            'at=$(printf "%b" "$at"); case "$at" in "$1"|/proc|/proc/*|/dev|/dev/*|/sys|/sys/*) ;; '
            '*) mount -o remount,bind,ro "$at" 2>/dev/null || '
            '! setpriv --reuid "$3" --regid "$4" --clear-groups test -w "$at" ;; esac; done; '
            'for at in /dev/shm /dev/mqueue; do if mountpoint -q "$at"; then mount -o remount,bind,ro "$at"; fi; done; '
            'if touch "$2" 2>/dev/null; then echo "$2 can be written" >&2; exit 90; fi; '
            'shift 2; cd /; exec setpriv --reuid "$1" --regid "$2" --clear-groups "${@:3}"'
        )
        as_root = [] if os.geteuid() == 0 else ["sudo", "-n", "-E"]
        self.prefix = [*as_root, "unshare", "--mount", "bash", "-c", script, "read-only", store,
                       str(self.folder / "written-elsewhere"), str(os.getuid()), str(os.getgid())]
        with self.output.open("wb") as output:
            self.process = subprocess.Popen(
                [*self.prefix, os.environ[BINARY_VARIABLE], "serve", "--config", str(self.configuration)],
                env=self.environment(), stdout=output, stderr=subprocess.STDOUT)


class OnlyTheStore(LivedIn):
    """A whole run with only `storage.folder` writable (REL-4.8)."""

    kind = ReadOnlyServer

    def processes(self):
        """The program itself, below what made it read only."""
        found = subprocess.run(["pgrep", "-f", f"serve --config {self.server.configuration}$"],
                               capture_output=True, text=True, check=True).stdout.split()
        name = Path(os.environ[BINARY_VARIABLE]).name
        return [int(pid) for pid in found if Path(f"/proc/{pid}/comm").read_text(encoding="ascii").strip() == name]

    def test_rel_4_8_case_21_a_whole_life_with_only_the_store_writable(self):
        self.live()
        [pid] = self.processes()
        for command in (["check"], ["storage", "check"], ["storage", "clean"], ["activity", "verify"]):
            finished = ceyx(*command, "--config", self.server.configuration, environment=self.server.environment(),
                            prefix=self.server.prefix)
            self.passed(finished)
        os.kill(pid, 15)
        self.assertEqual(self.server.process.wait(COMMAND_WITHIN_SECONDS), 0, self.server.printed())
        messages = self.server.messages()
        self.assertEqual((messages[:len(STARTED)], messages[-1]), (STARTED, "passed"))
        self.assertFalse(any(record["level"] == "error" for record in self.server.records()), messages)
