#!/usr/bin/env python3
"""Installs the Rust toolchain of `rust-toolchain.toml` from a manifest compared first (ENG-7.5).

The manifest of a version of Rust holds the SHA-256 of each part, which `rustup` compares. Without
arguments, this script downloads the manifest of the `channel` of `rust-toolchain.toml`, compares
its SHA-256 with that of `scripts/ci/rust_manifests.toml`, and only then runs `rustup toolchain
install`, with a server of this machine as its only source: it answers with the bytes that were
compared, and sends `rustup` to the server of Rust for each part. In a run of GitHub Actions, no
later step installs a toolchain by itself (`RUSTUP_AUTO_INSTALL`).

`origin <version>` prints the line of `rust_manifests.toml` for a version, once the signature of its
manifest is verified with `gpg` as that of the key of Rust.

Usage: python3 scripts/ci/rust_toolchain.py (in the folder of `rust-toolchain.toml`)
       python3 scripts/ci/rust_toolchain.py origin <version>
"""
import contextlib
import hashlib
import http.server
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import threading
import tomllib

import checked_download

SERVER = "https://static.rust-lang.org"
MANIFESTS = pathlib.Path(__file__).resolve().parent / "rust_manifests.toml"
VERSION = re.compile(r"[0-9]+\.[0-9]+\.[0-9]+")
LOCAL = "127.0.0.1"
FOUND, OK = 302, 200
KEY = "rust-key.gpg.ascii"
# The fingerprint of the key that signs the releases of Rust, as its project publishes it.
KEY_FINGERPRINT = "108F66205EAEB0AAA8DD5E1C85AB96E6FA1BE5FE"


def manifest_path(version):
    """Return the path of the manifest of a version in the server of Rust."""
    return f"/dist/channel-rust-{version}.toml"


def channel_of(text):
    """Return the version that `text`, a `rust-toolchain.toml`, names."""
    channel = tomllib.loads(text)["toolchain"]["channel"]
    if not VERSION.fullmatch(channel):
        raise checked_download.DownloadRefused(f"ENG-7.5: {channel} is not a version of Rust")
    return channel


def compared_manifest(version, text, fetch=checked_download.download):
    """Return the manifest of a version, compared with the SHA-256 that `text`, that of
    `rust_manifests.toml`, gives it; without one, nothing is downloaded."""
    sha256 = tomllib.loads(text)["manifest"].get(version)
    if sha256 is None:
        raise checked_download.DownloadRefused(
            f"ENG-7.5: Rust {version} has no SHA-256 in {MANIFESTS.name}")
    return checked_download.compared(fetch(SERVER + manifest_path(version)), sha256,
                                     f"the manifest of Rust {version}")


def answers(version, manifest):
    """Return what the server of this machine answers by itself: the manifest and its SHA-256."""
    path = manifest_path(version)
    line = f"{hashlib.sha256(manifest).hexdigest()}  {path.rsplit('/', 1)[-1]}\n"
    return {path: manifest, f"{path}.sha256": line.encode("ascii")}


@contextlib.contextmanager
def serving(own):
    """Serve `own`, bytes by path, on this machine, and send any other path to the server of Rust;
    yield the address."""

    class Handler(http.server.BaseHTTPRequestHandler):
        """Answers `rustup`."""

        def do_GET(self):
            """Answer with the bytes of the path, or with its address in the server of Rust."""
            content = own.get(self.path)
            self.send_response(FOUND if content is None else OK)
            if content is None:
                self.send_header("Location", SERVER + self.path)
            self.send_header("Content-Length", str(len(content or b"")))
            self.end_headers()
            self.wfile.write(content or b"")

        def log_message(self, *_arguments):
            """Print nothing: `rustup` says what it downloads."""

    server = http.server.ThreadingHTTPServer((LOCAL, 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        yield f"http://{LOCAL}:{server.server_port}"
    finally:
        server.shutdown()
        server.server_close()
        thread.join()


def install(address):
    """Run `rustup toolchain install` with the server at `address` as its source."""
    direct = ",".join(filter(None, (os.environ.get("NO_PROXY"), LOCAL)))
    environment = {**os.environ, "RUSTUP_DIST_SERVER": address, "NO_PROXY": direct,
                   "no_proxy": direct}
    subprocess.run(["rustup", "toolchain", "install", "--no-self-update"], check=True,
                   env=environment)


def install_toolchain():
    """Install the toolchain of this folder from its compared manifest."""
    version = channel_of(pathlib.Path("rust-toolchain.toml").read_text(encoding="utf-8"))
    manifest = compared_manifest(version, MANIFESTS.read_text(encoding="utf-8"))
    with serving(answers(version, manifest)) as address:
        install(address)
    variables = os.environ.get("GITHUB_ENV")
    if variables:
        with open(variables, "a", encoding="utf-8") as file:
            file.write("RUSTUP_AUTO_INSTALL=0\n")


def signed_by(folder, fingerprint):
    """Fail unless `manifest` in `folder` has the signature `manifest.asc` of the key `key`, whose
    fingerprint is `fingerprint`."""
    home = pathlib.Path(folder) / "home"
    home.mkdir(mode=0o700)
    gpg = ["gpg", "--homedir", str(home), "--batch", "--quiet"]
    subprocess.run([*gpg, "--import", str(pathlib.Path(folder) / "key")], check=True,
                   capture_output=True)
    checked = subprocess.run([*gpg, "--status-fd", "1", "--verify",
                              str(pathlib.Path(folder) / "manifest.asc"),
                              str(pathlib.Path(folder) / "manifest")],
                             capture_output=True, encoding="utf-8", check=False)
    valid = [line.split() for line in checked.stdout.splitlines() if " VALIDSIG " in line]
    if checked.returncode != 0 or len(valid) != 1 or valid[0][-1] != fingerprint:
        raise checked_download.DownloadRefused("ENG-7.5: the manifest has no signature of the key "
                                               f"{fingerprint}")


def print_origin(version, fetch=checked_download.download, fingerprint=KEY_FINGERPRINT):
    """Print the line of a version for `rust_manifests.toml`, from its signed manifest."""
    address = SERVER + manifest_path(version)
    with tempfile.TemporaryDirectory() as folder:
        for name, url in (("key", f"{SERVER}/{KEY}"), ("manifest", address),
                          ("manifest.asc", f"{address}.asc")):
            (pathlib.Path(folder) / name).write_bytes(fetch(url))
        signed_by(folder, fingerprint)
        manifest = (pathlib.Path(folder) / "manifest").read_bytes()
    print(f'"{version}" = "{hashlib.sha256(manifest).hexdigest()}"')


def main(arguments):
    """Install the toolchain, or print the origin of a version."""
    origin = len(arguments) == 2 and arguments[0] == "origin" and VERSION.fullmatch(arguments[1])
    if arguments and not origin:
        print("usage: rust_toolchain.py [origin <version>]")
        return 2
    try:
        if origin:
            print_origin(arguments[1])
        else:
            install_toolchain()
    except checked_download.DownloadRefused as error:
        print(error)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
