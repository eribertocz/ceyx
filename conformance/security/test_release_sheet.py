"""Delivery test cases 6 and 7 (REL-2.4, REL-2.2): an installation made of the release sheet alone.
Its configuration holds the keys the sheet binds and the folder of the store, and each command is
the one the sheet writes."""
import json
import os
import secrets
import subprocess
from pathlib import Path

from conformance.security.case import SESSION_COOKIE, SecurityCase
from conformance.security.provider import CLIENT_ID
from conformance.security.server import BINARY_VARIABLE, CLIENT_SECRET, Laboratory, Server
from conformance.security.sheet import BINDINGS, COMMANDS, STATE

COMMAND_WITHIN_SECONDS = 60
GROUP = "invented-installed"


class SheetServer(Server):
    """A server whose configuration is written from the bindings, as an installer writes it, beside the
    Accipiter it names, the laboratory."""

    def __init__(self, *arguments):
        super().__init__(*arguments)
        self.accipiter = Laboratory(self.certificates)
        self.issuer = arguments[2].issuer
        text = "\n".join(f"{key} = {value}" for key, value in self.bound())
        self.configuration.write_text(f"{text}\n", encoding="utf-8")

    def __exit__(self, *details):
        super().__exit__(*details)
        self.accipiter.__exit__(*details)

    def secret(self, name, text):
        """A secret in a file of its own, written as `secret_reference` says."""
        if BINDINGS["secret_reference"] != "file_table":
            raise AssertionError("the sheet names another form of a secret")
        path = self.folder / name
        path.write_text(text, encoding="ascii")
        return f"{{ file = {json.dumps(str(path))} }}"

    def bound(self):
        """Each key of the configuration, dotted, with its value in TOML."""
        text = json.dumps
        issuer = BINDINGS["issuer_keys"]
        entry = {
            "id": text("people"),
            "issuer": text(self.issuer),
            issuer["client_id"]: text(CLIENT_ID),
            issuer["client_secret"]: self.secret("client.secret", CLIENT_SECRET),
            issuer["groups_claim"]: text("groups"),
        }
        yield BINDINGS["listen_address"], text("127.0.0.1")
        yield BINDINGS["listen_port"], str(self.port)
        yield BINDINGS["public_url"], text(self.origin)
        yield BINDINGS["tls_certificate"], text(str(self.certificates.certificate))
        yield BINDINGS["tls_key"], text(str(self.certificates.key))
        yield BINDINGS["tls_trust_bundle"], text(str(self.certificates.authority))
        yield BINDINGS["issuers"], f"[{{ {', '.join(f'{key} = {value}' for key, value in entry.items())} }}]"
        mapping = BINDINGS["role_mapping"]
        yield mapping["key"], f"{{ {text(GROUP)} = {text(mapping['roles'][0])} }}"
        for number, generated in enumerate(BINDINGS["generated_secrets"]):
            yield generated["key"], self.secret(f"{number}.key", secrets.token_hex(generated["bytes"]))
        yield BINDINGS["peers"]["accipiter"], text(self.accipiter.address)
        yield BINDINGS["language"], text("es")
        yield STATE["configuration_key"], text(str(self.store))

    def environment(self):
        """The environment of the program: no secret, and no authority but those of the file."""
        given = super().environment()
        ours = {"TLS_CERTIFICATE", "TLS_KEY", "CLIENT_SECRET", "SIGNING_KEY", "SSL_CERT_FILE"}
        return {name: value for name, value in given.items()
                if name not in ours and not name.startswith("SESSION_KEY")}


class FromTheSheet(SecurityCase):
    """The installation, its server running."""

    def start_server(self, name="server", keys=None, store=None):
        server = SheetServer(f"{self.case_folder}/{name}", self.certificates, self.provider)
        self.servers.append(server)
        self.arguments = {"configuration": server.configuration}
        return self.stack.enter_context(server)

    def run_command(self, name, status=0, **places):
        """Runs the command `name` of the sheet, its places filled with the configuration of the
        case and `places`; gives its lines, once it ended with `status`."""
        given = {"configuration": self.server.configuration, **places}
        words = [word.format(**given) for word in COMMANDS[name].split()]
        finished = subprocess.run([os.environ[BINARY_VARIABLE], *words], env=self.server.environment(),
                                  capture_output=True, text=True, check=False, timeout=COMMAND_WITHIN_SECONDS)
        self.assertEqual((finished.returncode, finished.stderr), (status, ""), f"{name}: {finished.stdout}")
        return finished.stdout.splitlines()

    def check_passes(self):
        """The check of the sheet passes whole, Accipiter reached (ADM-2.3)."""
        lines = self.run_command("check_configuration")
        self.assertIn("ok accipiter.ready", lines)
        self.assertEqual(lines[-1], "passed", lines)

    def test_rel_2_4_case_6_the_keys_the_sheet_binds_pass_the_check_and_the_server_is_ready(self):
        # The server of the case is ready, or the case would have failed before it.
        self.check_passes()
        cookies = self.session_of(self.sign_in(groups=[GROUP]))
        capabilities = self.server.api("GET", "/api/v1/capabilities", cookies)
        self.assertEqual(json.loads(capabilities.body)["role"], BINDINGS["role_mapping"]["roles"][0])

    def test_rel_2_4_case_7_every_command_as_the_sheet_writes_it(self):
        used = {"start", "check_configuration"}

        def run(name, **places):
            used.add(name)
            return self.run_command(name, **places)

        self.assertEqual(COMMANDS["start"].format(configuration="x"), "serve --config x")
        [version] = run("version")
        self.assertRegex(version, r"^ceyx [0-9]+\.[0-9]+\.[0-9]+$")
        self.check_passes()
        self.assertEqual(run("probe"), ["passed"])
        cookies = self.session_of(self.sign_in(groups=[GROUP]))
        folder = Path(self.case_folder) / "backup"
        folder.mkdir()
        self.assertEqual(run("backup", destination=folder)[-2:], ["ok backup.write", "passed"])
        self.assertEqual(run("verify_backup", source=folder), ["ok archive.read", "passed"])

        self.server.ask_to_stop()
        self.assertEqual(self.server.process.wait(COMMAND_WITHIN_SECONDS), 0)
        self.server.store.rename(self.server.folder / "store-before")
        self.server.store.mkdir()
        self.assertEqual(run("restore", source=folder)[-2:], ["ok restore.write", "passed"])
        self.stack.enter_context(self.server)
        self.assertEqual(run("probe"), ["passed"])
        self.assertEqual(self.server.api("GET", "/api/v1/me", cookies).status, 401, "a backup holds no session")
        self.session_of(self.sign_in(groups=[GROUP]))
        self.assertIn(SESSION_COOKIE, cookies)
        self.assertEqual(used, set(COMMANDS), "a command of the sheet was not run")
