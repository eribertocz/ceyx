"""Sign-in test case 18 (SGN-1.3) over row 20 of the "Test cases" table of sign-in: a
configuration with an `http` issuer, with `HS256`, with a secret in the file, or with a role
without group. Ceyx does not start, each; the frame then finds no token or secret in what it
printed, in particular not the client secret written in the file."""
import os
import subprocess

from conformance.security.case import SecurityCase
from conformance.security.server import BINARY_VARIABLE, CLIENT_SECRET, STOP_WITHIN_SECONDS, Server

SECRET_FROM_ENVIRONMENT = 'client_secret = { env = "CLIENT_SECRET" }'
ENTRY = "[[identity.issuers]]\n"
READERS = "[roles]\nreaders = ["


class RefusedConfigurations(SecurityCase):
    """`ceyx serve` with a configuration it must refuse."""

    def refused(self, name, change):
        """Runs `ceyx serve` on the configuration of the case changed by `change`, and checks it
        did not start."""
        server = Server(f"{self.case_folder}/{name}", self.certificates, self.provider, self.extra_configuration)
        text = server.configuration.read_text(encoding="utf-8")
        changed = change(text)
        self.assertNotEqual(changed, text)
        server.configuration.write_text(changed, encoding="utf-8")
        self.servers.append(server)
        with server.output.open("wb") as output:
            finished = subprocess.run(
                [os.environ[BINARY_VARIABLE], "serve", "--config", str(server.configuration)],
                env=server.environment(),
                stdout=output,
                stderr=subprocess.STDOUT,
                timeout=STOP_WITHIN_SECONDS,
                check=False,
            )
        self.assertNotEqual(finished.returncode, 0, server.printed())

    def test_sgn_1_3_row_20_an_http_issuer(self):
        self.refused("http", lambda text: text.replace('issuer = "https://', 'issuer = "http://'))

    def test_sgn_1_3_row_20_hs256(self):
        self.refused("hs256", lambda text: text.replace(ENTRY, f'{ENTRY}algorithms = ["HS256"]\n'))

    def test_sgn_1_3_row_20_a_secret_in_the_file(self):
        written = f'client_secret = "{CLIENT_SECRET}"'
        self.refused("secret", lambda text: text.replace(SECRET_FROM_ENVIRONMENT, written))

    def test_sgn_1_3_row_20_a_role_without_group(self):
        self.refused("role", lambda text: text.replace(READERS, '[roles]\nauthors = []\nreaders = ['))
