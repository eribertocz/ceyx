"""The configuration of 0.4.0 through a whole start (REL-3): the authorities the file names, the
keys an installer makes and the roles it maps."""
import json
import os
import subprocess
from base64 import urlsafe_b64encode

from conformance.security.case import SESSION_COOKIE, SecurityCase
from conformance.security.server import BINARY_VARIABLE, READERS_GROUP, Server

# The test vector 1 of RFC 8032, section 7.1: a private key and its public key.
RFC_8032_KEY = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60"
RFC_8032_PUBLIC_KEY = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"
MAPPED_GROUP = "invented-mapped"
CHECK_WITHIN_SECONDS = 60


class InstalledServer(Server):
    """A server configured as an installer writes the file: the authority of the provider in
    `server.trusted_authorities` and nowhere else, `keys.signing` a file of 64 hexadecimal digits
    and the role of a group in `roles.mapping`."""

    def __init__(self, *arguments):
        super().__init__(*arguments)
        signing = self.folder / "signing.key"
        signing.write_text(f"{RFC_8032_KEY}\n", encoding="ascii")
        text = self.configuration.read_text(encoding="utf-8")
        for written, installed in (
            ("[server]\n", f"[server]\ntrusted_authorities = '{self.certificates.authority}'\n"),
            ('signing = [{ env = "SIGNING_KEY" }]\n', f"signing = {{ file = '{signing}' }}\n"),
            (f'readers = ["{READERS_GROUP}"]\n', f'mapping = {{ "{MAPPED_GROUP}" = "reader" }}\n'),
        ):
            if written not in text:
                raise AssertionError(f"the configuration has no {written!r}")
            text = text.replace(written, installed)
        self.configuration.write_text(text, encoding="utf-8")

    def environment(self):
        """The environment without the authority of the run: the platform does not trust it."""
        environment = super().environment()
        del environment["SSL_CERT_FILE"]
        return environment


class Delivery(SecurityCase):
    """A server started from the file of an installer."""

    def start_server(self, name="server", keys=None, store=None):
        folder = f"{self.case_folder}/{name}"
        server = InstalledServer(
            folder, self.certificates, self.provider, self.extra_configuration, keys, store)
        self.servers.append(server)
        return self.stack.enter_context(server)

    def test_rel_3_3_case_9_a_person_signs_in_at_an_issuer_of_a_trusted_authority(self):
        self.session_of(self.sign_in(groups=[MAPPED_GROUP]))

    def test_rel_3_3_case_9_without_the_key_the_same_issuer_is_not_reached(self):
        server = self.server
        text = server.configuration.read_text(encoding="utf-8")
        line = f"trusted_authorities = '{server.certificates.authority}'\n"
        self.assertIn(line, text)
        path = server.folder / "without.toml"
        path.write_text(text.replace(line, ""), encoding="utf-8")
        finished = subprocess.run(
            [os.environ[BINARY_VARIABLE], "check", "--config", str(path)],
            env=server.environment(), capture_output=True, text=True, check=False,
            timeout=CHECK_WITHIN_SECONDS,
        )
        self.assertEqual(finished.returncode, 1, finished.stdout)
        self.assertIn(
            "FAIL identity.discovery CYX_SIGN_PROVIDER_UNAVAILABLE /identity/issuers/0/issuer\n",
            finished.stdout,
        )

    def test_rel_3_6_case_12_the_key_set_publishes_the_public_key_of_rfc_8032(self):
        answer = self.server.request("GET", "/.well-known/ceyx-keys")
        self.assertEqual(answer.status, 200)
        [key] = json.loads(answer.body)["keys"]
        public = urlsafe_b64encode(bytes.fromhex(RFC_8032_PUBLIC_KEY)).rstrip(b"=").decode("ascii")
        self.assertEqual(key["x"], public)
        self.assertNotIn(RFC_8032_KEY, answer.text() + self.server.printed())

    def test_rel_3_5_only_the_groups_of_the_mapping_get_in(self):
        self.assertFalse(self.sign_in(groups=[READERS_GROUP]).cookies().get(SESSION_COOKIE))
        self.session_of(self.sign_in(groups=[READERS_GROUP, MAPPED_GROUP]))
