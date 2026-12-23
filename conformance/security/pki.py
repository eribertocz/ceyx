"""An invented certificate authority and one server certificate for `localhost`, made with the
`openssl` command, for the TLS of the server and of the stand-in provider of one run."""
import subprocess
from pathlib import Path

HOST = "localhost"

# The curve by its name, which some versions of `openssl` write out in full unless asked.
CURVE = ("-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1",
         "-pkeyopt", "ec_param_enc:named_curve", "-nodes")

# The digest of every signature: LibreSSL signs a certificate with SHA-1 unless asked, which rustls
# refuses.
DIGEST = "-sha256"

# The one configuration `openssl req` reads. The file of the machine may give extensions of its own,
# and LibreSSL, the `openssl` of macOS, then writes those of `-addext` a second time.
REQUEST_CONFIGURATION = """[req]
prompt = no
distinguished_name = name
[name]
CN = {name}
[authority]
subjectKeyIdentifier = hash
authorityKeyIdentifier = keyid:always
basicConstraints = critical,CA:TRUE
keyUsage = critical,keyCertSign,cRLSign
"""


def openssl(*arguments):
    """Runs `openssl` with `arguments`, failing on any error; gives what it wrote."""
    return subprocess.run(["openssl", *arguments], check=True, capture_output=True).stdout


def request(name, key, output, *more):
    """Runs `openssl req` for a new key, written to `key`, of the name `name`: writes `output`."""
    configuration = Path(output).with_suffix(".cnf")
    configuration.write_text(REQUEST_CONFIGURATION.format(name=name), encoding="ascii")
    openssl("req", "-config", str(configuration), DIGEST, *CURVE, "-keyout", str(key), "-out", str(output), *more)


def make_authority(name, key, certificate):
    """Makes the authority `name`: its key and its `certificate`, of two days."""
    request(name, key, certificate, "-x509", "-days", "2", "-extensions", "authority")
    refuse_repeated_extensions(certificate)


def extensions_of(certificate):
    """The names of the extensions of the file `certificate`, in their order, as `openssl` names
    them."""
    lines = openssl("asn1parse", "-in", str(certificate)).decode("ascii").splitlines()
    start = next((index for index, line in enumerate(lines) if "cont [ 3 ]" in line), len(lines))
    return [line.rpartition(":")[2].strip() for line in lines[start:] if "d=5 " in line and "OBJECT" in line]


def refuse_repeated_extensions(certificate):
    """Stops when an extension is twice in the file `certificate`: no client in Rust trusts it, and
    `ceyx` then says only `CYX_INTERNAL`, for want of any authority."""
    names = extensions_of(certificate)
    repeated = sorted({name for name in names if names.count(name) > 1})
    if repeated:
        version = openssl("version").decode("ascii").strip()
        raise RuntimeError(f"{version} wrote twice in {certificate}: {', '.join(repeated)}")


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
        make_authority("Invented security test authority", self.authority_key, self.authority)
        request(HOST, self.key, self.request)
        self.extensions.write_text(
            f"subjectAltName=DNS:{HOST}\nbasicConstraints=CA:FALSE\n"
            "extendedKeyUsage=serverAuth\nkeyUsage=critical,digitalSignature\n"
            "authorityKeyIdentifier=keyid\n",
            encoding="ascii",
        )
        openssl(
            "x509", "-req", DIGEST, "-in", str(self.request), "-CA", str(self.authority),
            "-CAkey", str(self.authority_key), "-CAcreateserial", "-out", str(self.certificate),
            "-days", "2", "-extfile", str(self.extensions),
        )
        pkcs8 = self.folder / "localhost-key-pkcs8.pem"
        openssl("pkcs8", "-topk8", "-nocrypt", "-in", str(self.key), "-out", str(pkcs8))
        self.key = pkcs8
