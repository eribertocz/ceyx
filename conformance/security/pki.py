"""An invented certificate authority and one server certificate for `localhost`, made with the
`openssl` command, for the TLS of the server and of the stand-in provider of one run."""
import subprocess
from pathlib import Path

HOST = "localhost"


def openssl(*arguments):
    """Runs `openssl` with `arguments`, failing on any error."""
    subprocess.run(["openssl", *arguments], check=True, capture_output=True)


class Certificates:
    """The files of the authority and of the certificate of `localhost`, under `folder`."""

    def __init__(self, folder):
        self.folder = Path(folder)
        self.authority = self.folder / "authority.pem"
        self.authority_key = self.folder / "authority-key.pem"
        self.certificate = self.folder / "localhost.pem"
        self.key = self.folder / "localhost-key.pem"
        self.extensions = self.folder / "localhost.ext"
        self.request = self.folder / "localhost.csr"
        self.make()

    def make(self):
        """Writes the authority, then the certificate of `localhost` it signs."""
        curve = ["-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes"]
        openssl(
            "req", "-x509", *curve, "-keyout", str(self.authority_key), "-out", str(self.authority),
            "-days", "2", "-subj", "/CN=Invented security test authority",
            "-addext", "basicConstraints=critical,CA:TRUE",
            "-addext", "keyUsage=critical,keyCertSign,cRLSign",
        )
        openssl(
            "req", *curve, "-keyout", str(self.key), "-out", str(self.request), "-subj", f"/CN={HOST}",
        )
        self.extensions.write_text(
            f"subjectAltName=DNS:{HOST}\nbasicConstraints=CA:FALSE\n"
            "extendedKeyUsage=serverAuth\nkeyUsage=critical,digitalSignature\n",
            encoding="ascii",
        )
        openssl(
            "x509", "-req", "-in", str(self.request), "-CA", str(self.authority),
            "-CAkey", str(self.authority_key), "-CAcreateserial", "-out", str(self.certificate),
            "-days", "2", "-extfile", str(self.extensions),
        )
        pkcs8 = self.folder / "localhost-key-pkcs8.pem"
        openssl("pkcs8", "-topk8", "-nocrypt", "-in", str(self.key), "-out", str(pkcs8))
        self.key = pkcs8
