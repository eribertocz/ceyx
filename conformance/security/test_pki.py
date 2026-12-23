"""The invented authority of the suites is the same with any `openssl` and any configuration of the
machine: a server that trusts it starts on every platform (REL-4.5, TST-1.3)."""
import os
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from conformance.security.pki import Certificates, extensions_of, openssl, refuse_repeated_extensions

AUTHORITY_EXTENSIONS = ["X509v3 Subject Key Identifier", "X509v3 Authority Key Identifier",
                        "X509v3 Basic Constraints", "X509v3 Key Usage"]

# A configuration of the machine that gives an authority extensions of its own.
MACHINE_CONFIGURATION = """[req]
distinguished_name = name
x509_extensions = authority
[name]
[authority]
basicConstraints = critical,CA:TRUE
keyUsage = critical,keyCertSign,cRLSign
nsComment = "of the machine"
"""

# An invented authority LibreSSL 3.1.2 made with `-addext` over such a configuration: its basic
# constraints and its key usage are there twice.
REPEATED = """-----BEGIN CERTIFICATE-----
MIIBojCCAUmgAwIBAgIJALfI3f1M38KEMAoGCCqGSM49BAMCMBMxETAPBgNVBAMM
CEludmVudGVkMB4XDTI2MTIyMzE3NDkzOVoXDTI2MTIyNTE3NDkzOVowEzERMA8G
A1UEAwwISW52ZW50ZWQwWTATBgcqhkjOPQIBBggqhkjOPQMBBwNCAASRTcJfFTM/
avaONPkYM42aHX35fZyIyYdi4zrhXnd0Xk72I48h4KU1A0ehjtE2BJo3UOcUZfMP
s1Gb4mV82VtIo4GFMIGCMB0GA1UdDgQWBBRGKlekmfljOoa5pLAQAcbzqtNQizAf
BgNVHSMEGDAWgBRGKlekmfljOoa5pLAQAcbzqtNQizAPBgNVHRMBAf8EBTADAQH/
MA4GA1UdDwEB/wQEAwIBBjAPBgNVHRMBAf8EBTADAQH/MA4GA1UdDwEB/wQEAwIB
BjAKBggqhkjOPQQDAgNHADBEAiAwHJ3C3vFAaAKjfU8CQ80aKUYw2DnNK/pQhS3/
T/TfpwIgNfdnGEBWe1WNH6Z338PM14iIdB17lbvh/EwjYYM1wps=
-----END CERTIFICATE-----
"""


class PkiTests(unittest.TestCase):
    """What `pki.py` makes, and what it refuses."""

    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.folder = Path(temporary.name)

    def test_rel_4_5_the_configuration_of_the_machine_gives_the_authority_nothing(self):
        configuration = self.folder / "machine.cnf"
        configuration.write_text(MACHINE_CONFIGURATION, encoding="ascii")
        with mock.patch.dict(os.environ, OPENSSL_CONF=str(configuration)):
            authority = Certificates(self.folder).authority
        self.assertEqual(extensions_of(authority), AUTHORITY_EXTENSIONS)

    def test_rel_4_5_an_authority_with_an_extension_twice_is_refused_by_name(self):
        certificate = self.folder / "repeated.pem"
        certificate.write_text(REPEATED, encoding="ascii")
        with self.assertRaisesRegex(RuntimeError, "wrote twice in .*: X509v3 Basic Constraints, X509v3 Key Usage"):
            refuse_repeated_extensions(certificate)

    def test_rel_4_5_every_certificate_is_signed_with_sha_256(self):
        made = Certificates(self.folder)
        for certificate in (made.authority, made.certificate):
            lines = openssl("asn1parse", "-in", str(certificate)).decode("ascii")
            self.assertEqual(lines.count("ecdsa-with-SHA256"), 2, lines)


if __name__ == "__main__":
    unittest.main()
